use std::sync::Arc;
use std::sync::mpsc::Sender;

use core_format::ExposureRange;
use core_geometry::{Mat4, Mesh, Scalar, Transform, Vec2, Vec3};
use core_volume::DrainHole;
use egui::Color32;
use egui::epaint::ViewportInPixels;
use egui_wgpu::{CallbackResources, CallbackTrait, ScreenDescriptor};

use crate::camera::OrbitCamera;
use crate::highlight::Painted;
use crate::plate::BuildPlate;
use crate::relief::Textures;
use crate::render::frame_time::CardTime;
use crate::render::gpu::{
    CutDraw, CutLine, Desk, DrainCut, ExposureBand, Floor, FrameInput, Look, MAX_BANDS, ModelDraw,
    PlateBox, ReliefDraw,
};
use crate::render::grid::{plate_lines, section_frame};
use crate::render::label;
use crate::render::lod::Light;
use crate::render::print_look::PrintLook;
use crate::render::references;
use crate::render::vertex::{LabelVertex, LineVertex, WideLine};
use crate::scene::{ObjectId, Scene};
use crate::ui::theme;
use crate::workspace::{SupportsView, ViewOptions};

/// How far each support group is drawn pulled towards the eye over the one after it, as a
/// share of its distance: pads of two groups, or a pad and the raft, lie in one plane, and
/// the lower group wins it. About sixteen steps of a 24-bit depth at the orbit distance.
const GROUP_PULL: f32 = 1e-4;

/// Millimetres a cut is drawn inside what it cuts: one level with a face — the top of a
/// raft, the floor of a step — would leave that face and the cap fighting for one depth.
const SECTION_INSET_MM: Scalar = 1e-3;

/// Millimetres the cap quad is grown past what it has to cover. It is clipped by the
/// stencil, so the only cost of a generous one is a few more fragments discarded.
const CAP_MARGIN_MM: f32 = 10.0;

/// One frame of the viewport, handed to egui and replayed inside its render pass.
///
/// It carries plain data rather than a borrow of the scene: egui runs `prepare` and
/// `paint` after the UI closure has returned, when the app state is borrowed elsewhere.
pub struct ViewportCallback {
    /// The panel the viewport fills, in points.
    rect: egui::Rect,
    view_projection: Mat4,
    eye: Vec3,
    section_mm: Option<Scalar>,
    bottom_cut_mm: Option<Scalar>,
    lines: Lines,
    models: Vec<ModelDraw>,
    markers: Vec<ModelDraw>,
    /// How many of the first `markers` are seen through the models.
    seen_through: usize,
    /// What the cut is capped against: the same solids that are drawn, counted into the
    /// stencil plane so that the cap covers the material the plane runs through.
    solids: Vec<ModelDraw>,
    cap: Vec<LineVertex>,
    bottom_cap: Vec<LineVertex>,
    /// The word lying in front of the plate, and the font atlas it samples.
    label: Vec<LabelVertex>,
    atlas: Option<std::sync::Arc<egui::ColorImage>>,
    /// The holes already cut into the models being drawn, in plate millimetres. The
    /// meshes still carry every triangle they had, so the shader is what subtracts them;
    /// see `docs/decisions/0073`.
    cuts: Vec<DrainCut>,
    /// The bodies of those cuts with the objects they are cut into: what the inside of a
    /// hole is drawn from, in place of a mesh of its own; see ADR 0201.
    cut_surfaces: Vec<CutDraw>,
    /// Where the last drainage check found resin with no way out, in plate millimetres:
    /// the cavity is painted red inside these boxes and nowhere else; see ADR 0200.
    pockets: Vec<PlateBox>,
    /// The build volume of each plate drawn beside the one in front (ADR 0498).
    beside_volumes: Vec<PlateBox>,
    /// How the supports are drawn this frame, the camera taken in.
    supports: SupportsView,
    /// The models drawn with their own texture on them: only the Relief tool asks for it,
    /// and only a model that still carries one can be drawn that way.
    reliefs: Vec<ReliefDraw>,
    bands: Vec<ExposureBand>,
    band_floor_mm: f32,
    volume_mm: [Vec3; 2],
    cut_line: Option<CutLine>,
    /// How the render view shades the models, or `None` for the working view.
    look: Option<Look>,
    /// Whether the models are drawn seen through, so a cavity that holds resin can be
    /// looked into; see `docs/design/viewport.md`.
    xray: bool,
    /// Whether the plate's grid is drawn into it.
    grid: bool,
    /// Whether the models' levels are still changing from frame to frame.
    light: bool,
    /// Each lighter level drawn with the mesh it lightens, drawn until it is on the card.
    stand_ins: Vec<(Arc<Mesh>, Arc<Mesh>)>,
    /// The plate the models cast their shadow on.
    floor: Floor,
    /// How long the window's pass over its panels took on the frame before, milliseconds.
    ui_ms: f32,
    /// Where the card's time over each frame goes, with the models' faces it drew.
    report: Option<Sender<CardTime>>,
    /// Where the card says how many frames the picture at rest has averaged.
    settled: Option<Arc<std::sync::atomic::AtomicU32>>,
    faces: Option<usize>,
}

/// Lines in plate millimetres: the plate's own, one pixel across, and the edges
/// `highlighting` marks over the models, wider.
#[derive(Default)]
struct Lines {
    thin: Vec<LineVertex>,
    wide: Vec<WideLine>,
}

impl Lines {
    /// The plate's outline, grid and volume, with its outline again at each cut height.
    fn of_plate(plate: &BuildPlate, cuts_mm: impl Iterator<Item = Scalar>) -> Self {
        let mut thin = plate_lines(plate);
        for height in cuts_mm {
            thin.extend(section_frame(plate, height));
        }
        Self {
            thin,
            wide: Vec::new(),
        }
    }
}

/// The exposure bands washed over the models, and the height below which one shows
/// nothing because the bottom block keeps the resin's own ramp; see ADR 0090.
#[derive(Clone, Copy, Default)]
pub struct Banding<'a> {
    pub ranges: &'a [ExposureRange],
    pub floor_mm: Scalar,
}

/// How the models are painted this frame, as opposed to where they stand.
#[derive(Clone, Copy, Default)]
pub struct Shading<'a> {
    /// The angle past which a surface is washed with the overhang colour, or `None` while
    /// nothing is asking about supports.
    pub overhang_deg: Option<f32>,
    /// The height the models are cut at, or `None` to draw them whole.
    pub section_mm: Option<Scalar>,
    /// The height below which they are cut away, or `None` to draw them down to the plate.
    pub bottom_cut_mm: Option<Scalar>,
    pub banding: Banding<'a>,
    /// The texture each model is drawn with, which is what the Relief tool shows: the
    /// picture it would press, or the one the model carries. `None` draws every model flat.
    pub textures: Option<&'a Textures>,
    /// The Cut tool's plane, traced over the model it is set on.
    pub cut_line: Option<CutLine>,
    /// The support groups left out of the view, by group number.
    pub hidden_groups: &'a [bool],
    /// What a click under the resting cursor would put down, and what else is not there yet.
    pub ghosts: &'a [Ghost],
    /// The lighter levels drawn in place of heavy meshes.
    pub light: Option<&'a Light>,
    /// One model drawn as another mesh: the Repair tool's, with some shells hidden.
    pub stand_in: Option<(ObjectId, &'a Arc<Mesh>)>,
    /// One model drawn in the colours of its faces: the Cut tool's.
    pub painted: Option<&'a Painted>,
    /// The render view's look of the print, or `None` for the working view.
    pub print_look: Option<PrintLook>,
}

/// `plate`'s build volume less its inset, low and high corner: where a model stands unmarked.
fn volume_of(plate: &BuildPlate) -> [Vec3; 2] {
    let (low, high) = plate.usable_area();
    [low.extend(0.0), high.extend(plate.z_mm)]
}

impl ViewportCallback {
    /// `rect` is the panel the viewport fills, in points.
    pub fn new(
        scene: &Scene,
        plate: &BuildPlate,
        camera: &OrbitCamera,
        view: ViewOptions,
        shading: Shading<'_>,
        rect: egui::Rect,
    ) -> Self {
        let supports = view.supports.seen_by(camera);
        let draws = drawn(scene, &shading, supports);
        let Shading {
            section_mm,
            bottom_cut_mm,
            banding,
            cut_line,
            light,
            print_look,
            ..
        } = shading;
        let section_mm = section_mm.map(|height| height - SECTION_INSET_MM);
        let bottom_cut_mm = bottom_cut_mm.map(|height| height + SECTION_INSET_MM);
        let Draws {
            models,
            mut markers,
            seen_through,
            solids,
            cuts,
            cut_surfaces,
            pockets,
            reliefs,
            needles,
        } = draws;
        let cuts_mm = section_mm.into_iter().chain(bottom_cut_mm);
        let mut stage = Stage::of(scene, plate, print_look.is_some(), cuts_mm);
        markers.extend(stage.props);
        (stage.lines.thin).extend(supports::cut_between(needles, bottom_cut_mm, section_mm));
        Self {
            rect,
            view_projection: camera.view_projection(rect.width() / rect.height()),
            eye: camera.eye(),
            section_mm,
            bottom_cut_mm,
            lines: stage.lines,
            models,
            markers,
            seen_through,
            solids,
            cap: cap_at(scene, plate, section_mm),
            bottom_cap: cap_at(scene, plate, bottom_cut_mm),
            label: stage.label,
            atlas: stage.atlas,
            cuts,
            cut_surfaces,
            pockets,
            beside_volumes: Vec::new(),
            supports,
            reliefs,
            bands: bands_of(banding.ranges),
            band_floor_mm: banding.floor_mm,
            volume_mm: volume_of(plate),
            cut_line,
            look: print_look.map(|look| Look {
                desk: stage.desk,
                ..look.shading(camera, rect.size(), scene.world_bounds().as_ref())
            }),
            xray: view.xray,
            grid: view.grid && print_look.is_none(),
            light: light.is_some_and(|light| light.settling),
            stand_ins: stand_ins_of(scene, light),
            floor: Floor {
                near_corner_mm: Vec2::ZERO,
                size_mm: Vec2::new(plate.x_mm, plate.y_mm),
            },
            ui_ms: 0.0,
            report: None,
            settled: None,
            faces: None,
        }
    }

    /// The same frame, telling `settled` how many frames its picture at rest has averaged.
    pub fn settling(mut self, settled: Arc<std::sync::atomic::AtomicU32>) -> Self {
        self.settled = Some(settled);
        self
    }

    /// The same frame, logged with what the window's last pass over its panels took, and
    /// with the card's time over it sent to `report` beside the models' `faces` it draws,
    /// or not sent where `faces` is `None`.
    pub fn timed(mut self, ui_ms: f32, report: Sender<CardTime>, faces: Option<usize>) -> Self {
        self.ui_ms = ui_ms;
        self.report = Some(report);
        self.faces = faces;
        self
    }
}

/// What stands round the models: the printer's plate, its lines and its Front word, or in
/// the render view, the printer put away, a mat among props.
struct Stage {
    lines: Lines,
    label: Vec<LabelVertex>,
    atlas: Option<Arc<egui::ColorImage>>,
    props: Vec<ModelDraw>,
    desk: Desk,
}

impl Stage {
    fn of(
        scene: &Scene,
        plate: &BuildPlate,
        render_view: bool,
        cuts_mm: impl Iterator<Item = Scalar>,
    ) -> Self {
        if render_view {
            let (props, desk) = references::set(plate, scene.world_bounds());
            return Self {
                lines: Lines::default(),
                label: Vec::new(),
                atlas: None,
                props,
                desk,
            };
        }
        let (label, atlas) = label::front(plate);
        Self {
            lines: Lines::of_plate(plate, cuts_mm),
            label,
            atlas,
            props: Vec::new(),
            desk: Desk::default(),
        }
    }
}

/// What the objects on the plate come to this frame, the ghost of a click included.
fn drawn(scene: &Scene, shading: &Shading<'_>, supports: SupportsView) -> Draws {
    let mut draws = Draws::of(scene, shading, supports);
    for ghost in shading.ghosts {
        draws.ghost(scene, shading.light, ghost);
    }
    draws
}

/// What a click is about to put down, drawn over the plate in `colour` and never capped:
/// it is not part of the print yet.
#[derive(Clone)]
pub struct Ghost {
    pub shape: GhostShape,
    pub colour: Color32,
}

/// What a ghost is: a body drawn as it stands, or a hole drawn cut.
#[derive(Clone)]
pub enum GhostShape {
    /// A body standing on a model: a support, a blocker, the point of a channel.
    /// `mesh` is placed by `transform`: the identity for one already in plate coordinates.
    Body {
        mesh: Arc<Mesh>,
        transform: Transform,
    },
    /// A hole about to be drilled into object `id`, in its own space, cut the way a
    /// drilled one is; `into` is the support group it goes into, in plate coordinates, where
    /// it is not the model.
    Hole {
        id: ObjectId,
        hole: DrainHole,
        into: Option<Arc<Mesh>>,
    },
    /// A body inside a model, in plate coordinates, seen through the model.
    Inside { mesh: Arc<Mesh> },
}

/// The bands the shader washes the models with, each in the tint its own fields carry.
/// Past `MAX_BANDS` a band is left untinted: only the picture is short, never the print.
fn bands_of(ranges: &[ExposureRange]) -> Vec<ExposureBand> {
    ranges
        .iter()
        .take(MAX_BANDS)
        .enumerate()
        .map(|(index, range)| {
            ExposureBand::new(range.from_mm, range.to_mm, theme::band_tint(index))
        })
        .collect()
}

/// The cap quad at `height_mm`, or none while nothing is cut there.
fn cap_at(scene: &Scene, plate: &BuildPlate, height_mm: Option<Scalar>) -> Vec<LineVertex> {
    height_mm.map_or_else(Vec::new, |height| cap_quad(scene, plate, height))
}

/// Two triangles lying in the cutting plane, covering everything that could be cut. The
/// stencil decides which of their fragments survive, so the quad only has to be big
/// enough, never exact.
fn cap_quad(scene: &Scene, plate: &BuildPlate, height_mm: Scalar) -> Vec<LineVertex> {
    let (mut low, mut high) = (Vec2::ZERO, Vec2::new(plate.x_mm, plate.y_mm));
    if let Some(bounds) = scene.world_bounds() {
        low = low.min(bounds.mins.truncate());
        high = high.max(bounds.maxs.truncate());
    }
    quad_at(low, high, height_mm)
}

/// `cap`, a cap quad at its own height, grown to cover `low..high` too; none stays none.
fn cap_over(cap: &[LineVertex], (low, high): (Vec2, Vec2)) -> Vec<LineVertex> {
    let Some(first) = cap.first() else {
        return Vec::new();
    };
    let margin = Vec2::splat(CAP_MARGIN_MM);
    let corners = cap.iter().map(|v| Vec2::new(v.position[0], v.position[1]));
    let (low, high) = corners.fold((low, high), |(low, high), at| {
        (low.min(at + margin), high.max(at - margin))
    });
    quad_at(low, high, first.position[2])
}

/// Two triangles over `low..high` at `height_mm`, `CAP_MARGIN_MM` past it on every side.
fn quad_at(low: Vec2, high: Vec2, height_mm: Scalar) -> Vec<LineVertex> {
    let corner =
        |x: f32, y: f32| LineVertex::new(Vec3::new(x, y, height_mm), theme::scene().section_cap);
    let (low, high) = (
        low - Vec2::splat(CAP_MARGIN_MM),
        high + Vec2::splat(CAP_MARGIN_MM),
    );
    vec![
        corner(low.x, low.y),
        corner(high.x, low.y),
        corner(high.x, high.y),
        corner(low.x, low.y),
        corner(high.x, high.y),
        corner(low.x, high.y),
    ]
}

/// Each lighter level `light` draws, with the mesh of the model it lightens.
fn stand_ins_of(scene: &Scene, light: Option<&Light>) -> Vec<(Arc<Mesh>, Arc<Mesh>)> {
    let levels = light.into_iter().flat_map(|light| &light.meshes);
    levels
        .filter_map(|(id, level)| {
            let object = scene.get(*id)?;
            Some((Arc::clone(level), Arc::clone(object.printed())))
        })
        .collect()
}

/// The angle a surface may lean from vertical, as the sine the shader compares against.
/// A wall is zero and a ceiling one, which is what a face normal's downward part reads.
fn marking(overhang_deg: f32) -> f32 {
    overhang_deg.to_radians().sin().clamp(0.0, 1.0)
}

impl CallbackTrait for ViewportCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &ScreenDescriptor,
        egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let started = web_time::Instant::now();
        super::with_resources(callback_resources, |resources| {
            resources.report_to(self.report.clone(), self.faces);
            if let Some(settled) = &self.settled {
                resources.report_samples_to(Arc::clone(settled));
            }
            resources.prepare(
                device,
                queue,
                FrameInput {
                    view_projection: self.view_projection,
                    eye: self.eye,
                    section_mm: self.section_mm,
                    lines: &self.lines.thin,
                    wide_lines: &self.lines.wide,
                    models: &self.models,
                    markers: &self.markers,
                    seen_through: self.seen_through,
                    solids: &self.solids,
                    cap: &self.cap,
                    bottom_cut_mm: self.bottom_cut_mm,
                    bottom_cap: &self.bottom_cap,
                    label: &self.label,
                    atlas: self.atlas.clone(),
                    cuts: &self.cuts,
                    cut_surfaces: &self.cut_surfaces,
                    pockets: &self.pockets,
                    beside: &self.beside_volumes,
                    reliefs: &self.reliefs,
                    bands: &self.bands,
                    band_floor_mm: self.band_floor_mm,
                    volume_mm: Some(self.volume_mm),
                    cut_line: self.cut_line,
                    look: self.look,
                    xray: self.xray,
                    floor: Some(self.floor),
                    grid: self.grid,
                    light: self.light,
                    stand_ins: &self.stand_ins,
                },
            );
            // The same pixels egui hands `paint` its viewport for, so the copy lands
            // exactly where the scene was drawn.
            let viewport = ViewportInPixels::from_points(
                &self.rect,
                screen.pixels_per_point,
                screen.size_in_pixels,
            );
            resources.draw(device, queue, egui_encoder, screen.size_in_pixels, viewport);
            resources.log_frame(started, self.ui_ms);
        });
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &CallbackResources,
    ) {
        super::resources(callback_resources, |resources| {
            resources.present(render_pass)
        });
    }
}

mod beside;
mod draws;
mod highlight;
mod supports;

use draws::Draws;
#[cfg(test)]
pub(crate) use draws::cuts_of;

#[cfg(test)]
mod tests;
