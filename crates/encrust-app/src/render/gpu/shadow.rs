//! The contact shadow under the models: baked into a texture over the plate when what
//! stands on it changes, and laid on the plate every frame; see `docs/design/viewport.md`.

use std::hash::{DefaultHasher, Hash, Hasher};

use super::pipelines::{SHADOW_FORMAT, Shadowing};
use super::*;

/// Texels along each side of the shadow's texture. A plate is a few hundred millimetres
/// across, so a texel is under a millimetre, finer than the blur that softens it.
const SHADOW_TEXELS: u32 = 512;

/// The two textures the shadow is baked through, and what it was last baked from.
pub(super) struct ContactShadow {
    pipelines: Shadowing,
    silhouette: wgpu::TextureView,
    blurred: wgpu::TextureView,
    /// The silhouette as the blur reads it, and the blurred shadow as the plate reads it.
    silhouette_group: wgpu::BindGroup,
    blurred_group: wgpu::BindGroup,
    bake: Bake,
}

/// What the shadow was last baked from, what this frame would bake it from, and whether
/// this frame waits: one of light copies of models standing where they were cast does.
#[derive(Debug, Default)]
pub(super) struct Bake {
    pub(super) baked: Option<u64>,
    pub(super) wanted: Option<u64>,
    held: bool,
    /// Where the models stand whatever their level of detail, wanted and when last baked.
    placed: u64,
    baked_placed: u64,
}

impl Bake {
    /// Notes what this frame would bake from, `wanted`, its models standing at `placed`.
    /// Moved models cast at once, light copies or not, so no shadow outlives its models.
    pub(super) fn want(&mut self, wanted: Option<u64>, placed: u64, light: bool) {
        self.held = light && placed == self.baked_placed;
        if !self.held {
            self.wanted = wanted;
            self.placed = placed;
        }
    }

    pub(super) fn due(&self) -> bool {
        !self.held && self.wanted.is_some() && self.wanted != self.baked
    }

    /// Notes the shadow baked from what was wanted.
    pub(super) fn mark_baked(&mut self) {
        self.baked = self.wanted;
        self.baked_placed = self.placed;
    }
}

impl ContactShadow {
    pub(super) fn new(device: &wgpu::Device, pipelines: Shadowing) -> Self {
        let texture = |label| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: SHADOW_TEXELS,
                        height: SHADOW_TEXELS,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: SHADOW_FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&wgpu::TextureViewDescriptor::default())
        };
        let silhouette = texture("viewport_shadow_silhouette");
        let blurred = texture("viewport_shadow_blurred");
        let group = |view: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("viewport_shadow"),
                layout: &pipelines.floor.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&pipelines.floor.sampler),
                    },
                ],
            })
        };
        Self {
            silhouette_group: group(&silhouette),
            blurred_group: group(&blurred),
            pipelines,
            silhouette,
            blurred,
            bake: Bake::default(),
        }
    }

    /// Notes what this frame's shadow is cast by, or that there is none to cast.
    pub(super) fn want(&mut self, frame: &FrameInput<'_>) {
        self.bake
            .want(wanted_by(frame), placed_by(frame), frame.light);
    }

    /// Whether the plate is to be darkened this frame.
    pub(super) fn shows(&self) -> bool {
        self.bake.wanted.is_some()
    }
}

/// What `frame` would bake the shadow from, `None` with no plate to lay it on.
fn wanted_by(frame: &FrameInput<'_>) -> Option<u64> {
    frame.floor.map(|floor| cast_by(frame, floor))
}

/// What the shadow is cast by, as one number: the plate, and every model's mesh, faces
/// and placement. Hashing a placement costs the same for a model of millions of triangles
/// as for one of twelve, which is what lets the bake be skipped on a frame nothing moved.
fn cast_by(frame: &FrameInput<'_>, floor: Floor) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytemuck::bytes_of(&floor.area()).hash(&mut hasher);
    hash_casters(frame, &mut hasher);
    hasher.finish()
}

/// Where the plate and every model stand, as one number, whatever level of detail they are
/// drawn at: what a frame of light copies bakes again for.
pub(super) fn placed_by(frame: &FrameInput<'_>) -> u64 {
    let mut hasher = DefaultHasher::new();
    if let Some(floor) = frame.floor {
        bytemuck::bytes_of(&floor.area()).hash(&mut hasher);
    }
    for draw in frame.models.iter().chain(frame.markers) {
        bytemuck::bytes_of(&draw.instance).hash(&mut hasher);
    }
    for draw in frame.reliefs {
        bytemuck::bytes_of(&draw.instance).hash(&mut hasher);
    }
    hasher.finish()
}

/// A draw's mesh, faces and placement, into `hasher`.
pub(super) fn hash_draw(draw: &ModelDraw, hasher: &mut DefaultHasher) {
    (Arc::as_ptr(&draw.mesh) as usize).hash(hasher);
    draw.faces.hash(hasher);
    bytemuck::bytes_of(&draw.instance).hash(hasher);
}

/// Every model's and marker's mesh, faces and placement, into `hasher`.
pub(super) fn hash_casters(frame: &FrameInput<'_>, hasher: &mut DefaultHasher) {
    for draw in frame.models.iter().chain(frame.markers) {
        hash_draw(draw, hasher);
    }
    for draw in frame.reliefs {
        (Arc::as_ptr(&draw.mesh) as usize).hash(hasher);
        bytemuck::bytes_of(&draw.instance).hash(hasher);
    }
}

impl ViewportResources {
    /// Bakes the shadow again if what casts it changed since it was last baked.
    pub fn bake_shadow(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let shadow = &self.shadow;
        if !shadow.bake.due() {
            return;
        }
        {
            let mut pass = shadow_pass(encoder, &shadow.silhouette, "viewport_shadow_cast");
            pass.set_bind_group(0, &self.globals_bind_group, &[]);
            pass.set_vertex_buffer(1, self.instances.buffer.slice(..));
            self.cast(&mut pass);
        }
        {
            let mut pass = shadow_pass(encoder, &shadow.blurred, "viewport_shadow_blur");
            pass.set_pipeline(&shadow.pipelines.blur);
            pass.set_bind_group(0, &self.globals_bind_group, &[]);
            pass.set_bind_group(1, &shadow.silhouette_group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.shadow.bake.mark_baked();
        self.shadow_baked = true;
    }

    /// Lays every model of the frame flat onto the silhouette.
    fn cast(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.shadow.pipelines.silhouette);
        for (index, draw) in self.frame.models.iter().enumerate() {
            let Some(mesh) = self.meshes.get(&draw.key) else {
                continue;
            };
            let instance = index as u32;
            for piece in &mesh.pieces {
                if piece.faces.start < draw.faces.start || piece.faces.end > draw.faces.end {
                    continue;
                }
                pass.set_vertex_buffer(0, piece.vertices.slice(..));
                pass.set_index_buffer(piece.indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..piece.index_count, 0, instance..instance + 1);
            }
        }
        pass.set_pipeline(&self.shadow.pipelines.silhouette_relief);
        for (index, (key, _)) in self.frame.reliefs.iter().enumerate() {
            let Some(relief) = self.reliefs.get(key) else {
                continue;
            };
            let instance = self.frame.relief_base + index as u32;
            for (buffer, count) in &relief.pieces {
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..*count, instance..instance + 1);
            }
        }
    }

    /// Fills the plate's surface, before anything that stands on it is drawn.
    pub(super) fn paint_plate(&self, render_pass: &mut wgpu::RenderPass<'static>) {
        if !self.shadow.shows() {
            return;
        }
        render_pass.set_pipeline(&self.shadow.pipelines.plate);
        render_pass.draw(0..6, 0..1);
    }

    /// Darkens the plate under the models by the baked shadow.
    pub(super) fn paint_shadow(&self, render_pass: &mut wgpu::RenderPass<'static>) {
        if !self.shadow.shows() {
            return;
        }
        render_pass.set_pipeline(&self.shadow.pipelines.floor.pipelines);
        render_pass.set_bind_group(1, &self.shadow.blurred_group, &[]);
        render_pass.draw(0..6, 0..1);
    }
}

/// A pass over one of the shadow's textures, cleared to no shadow at all.
fn shadow_pass<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    label: &'static str,
) -> wgpu::RenderPass<'a> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        multiview_mask: None,
        timestamp_writes: None,
        occlusion_query_set: None,
    })
}

#[cfg(test)]
mod tests {
    use core_geometry::{Transform, Vec2, Vec3};

    use super::*;
    use crate::render::vertex::NOT_MARKED;

    fn floor() -> Floor {
        Floor {
            near_corner_mm: Vec2::ZERO,
            size_mm: Vec2::new(200.0, 120.0),
        }
    }

    fn placed(mesh: &Arc<Mesh>, at: Vec3) -> ModelDraw {
        let instance = ModelInstance::new(
            Transform::from_translation(at),
            theme::scene().object,
            NOT_MARKED,
        );
        ModelDraw::whole(Arc::clone(mesh), instance)
    }

    fn frame(models: &[ModelDraw]) -> FrameInput<'_> {
        FrameInput {
            floor: Some(floor()),
            ..fixtures::frame(models)
        }
    }

    /// The bake is skipped on a frame nothing moved in, which is every frame of an orbit;
    /// moving a model or resizing the plate bakes it again.
    #[test]
    fn the_shadow_is_baked_again_only_when_what_casts_it_changes() {
        let mesh = Arc::new(Mesh::new(vec![Vec3::ZERO; 3], vec![[0, 1, 2]]));
        let still = [placed(&mesh, Vec3::ZERO)];
        let moved = [placed(&mesh, Vec3::X)];

        let first = cast_by(&frame(&still), floor());
        assert_eq!(first, cast_by(&frame(&still), floor()));
        assert_ne!(first, cast_by(&frame(&moved), floor()));
        let wider = Floor {
            size_mm: Vec2::new(300.0, 120.0),
            ..floor()
        };
        assert_ne!(first, cast_by(&frame(&still), wider));
    }

    /// Another model picked while the levels settle changes its colour on a light frame: the
    /// plate, its grid and its shadow stay, cast again from the light copies.
    #[test]
    fn a_light_frame_whose_models_changed_still_lays_the_plate() {
        let mesh = Arc::new(Mesh::new(vec![Vec3::ZERO; 3], vec![[0, 1, 2]]));
        let (still, moved) = ([placed(&mesh, Vec3::ZERO)], [placed(&mesh, Vec3::X)]);
        let mut bake = Bake::default();
        let whole = frame(&still);
        bake.want(wanted_by(&whole), placed_by(&whole), whole.light);
        bake.mark_baked();
        let light = FrameInput {
            light: true,
            ..frame(&moved)
        };
        bake.want(wanted_by(&light), placed_by(&light), light.light);
        assert!(
            bake.wanted.is_some(),
            "the plate is laid on the light frame"
        );
        assert!(bake.due(), "and the light copies cast its shadow at once");
    }

    /// An orbit's light copies keep the last shadow, even one wanted and never baked:
    /// baked from them it would be the light copies' shadow until the next change.
    #[test]
    fn light_copies_standing_still_never_bake_the_shadow() {
        let mut bake = Bake::default();
        bake.want(Some(1), 10, false);
        bake.mark_baked();
        bake.want(Some(2), 10, false);
        bake.want(Some(3), 10, true);
        assert!(!bake.due(), "the light frame bakes nothing");
        assert_eq!(
            bake.wanted,
            Some(2),
            "and leaves what the whole frame wanted"
        );
        bake.want(Some(2), 10, false);
        assert!(bake.due(), "which the next whole frame bakes");
    }

    /// Another plate brought to the front while its models are light copies: the last
    /// plate's shadow is never laid again, nor is the plate ever left without one.
    #[test]
    fn moved_light_copies_cast_at_once_and_whole_models_after() {
        let mut bake = Bake::default();
        bake.want(Some(1), 10, false);
        bake.mark_baked();

        bake.want(Some(2), 20, true);
        assert!(
            bake.due(),
            "the moved light copies cast their shadow at once"
        );
        bake.mark_baked();
        bake.want(Some(3), 20, true);
        assert!(!bake.due(), "and keep it while they stand still");

        bake.want(Some(4), 20, false);
        assert!(bake.due(), "the whole models cast it again");
    }
}
