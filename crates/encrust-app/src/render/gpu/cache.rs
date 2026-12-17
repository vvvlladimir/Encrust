//! The meshes on the card: which a frame draws, uploading what it lacks, and letting go of
//! what no frame has drawn for a while.

use super::*;

impl ViewportResources {
    /// Uploads every mesh the frame draws and records which piece of it to paint.
    pub(super) fn record(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameInput<'_>,
    ) {
        // Every draw of a mesh is read before any of it is uploaded: a shell drawn whole
        // and its cavity drawn on its own share one cache entry, whose pieces have to
        // break where either of them starts and ends.
        let splits = splits_of(
            frame
                .models
                .iter()
                .chain(frame.markers)
                .chain(frame.solids)
                .chain(cut_draws(frame)),
        );
        self.bake_new(device, frame, &splits);
        let kinds = [
            (frame.models, false),
            (frame.markers, false),
            (frame.solids, true),
        ];
        for (draws, solid) in kinds {
            for draw in draws {
                let drawn = self.drawn(device, draw, &splits, frame);
                match solid {
                    true => self.frame.solids.push(drawn),
                    false => self.frame.models.push(drawn),
                }
            }
        }
        for draw in frame.reliefs {
            let key = self.cache_relief(device, queue, draw);
            self.frame.reliefs.push((key, draw.instance.is_mirrored()));
        }
        for cut in frame.cut_surfaces {
            let body = self.drawn(device, &cut.body, &splits, frame);
            let solid = self.drawn(device, &cut.solid, &splits, frame);
            self.frame.cuts.push((body, solid));
        }
    }

    /// One draw's mesh in the cache, and which of its pieces this draw paints.
    pub(super) fn drawn(
        &mut self,
        device: &wgpu::Device,
        draw: &ModelDraw,
        splits: &Splits,
        frame: &FrameInput<'_>,
    ) -> Drawn {
        let at = &splits[&(Arc::as_ptr(&draw.mesh) as usize)];
        if let Some(stand_in) = self.stand_in(device, draw, at, frame) {
            return stand_in;
        }
        let key = self.cache(device, &draw.mesh, at, draw.normals.as_deref());
        let bounds = self.meshes.get(&key).and_then(|held| held.bounds.as_ref());
        let seen = visible::seen(bounds, &draw.instance, frame);
        Drawn {
            key,
            mirrored: draw.instance.is_mirrored(),
            faces: draw.faces.clone(),
            opaque: draw.instance.is_opaque(),
            seen,
        }
    }

    /// Lets go of every mesh no frame has drawn for `KEEP_UNDRAWN`, and every texture
    /// nobody drew this frame: it was taken off the plate or replaced.
    pub(super) fn drop_what_nobody_drew(&mut self) {
        let live: HashSet<usize> = self
            .frame
            .models
            .iter()
            .chain(&self.frame.solids)
            .chain(
                self.frame
                    .cuts
                    .iter()
                    .flat_map(|(body, solid)| [body, solid]),
            )
            .map(|drawn| drawn.key)
            .collect();
        let now = web_time::Instant::now();
        self.meshes.retain(|key, held| {
            if live.contains(key) {
                held.drawn_at = now;
            }
            now.duration_since(held.drawn_at) < KEEP_UNDRAWN
        });
        let textured: HashSet<usize> = self.frame.reliefs.iter().map(|(key, _)| *key).collect();
        self.reliefs.retain(|key, _| textured.contains(key));
        self.baking.forget_unasked(KEEP_UNDRAWN);
    }

    /// Uploads a mesh the first time it is seen, or again once a draw asks for a part of
    /// it the pieces do not break at, and returns its cache key. `splits` are face indices
    /// no piece may straddle, so that a draw of part of the mesh is a whole number of
    /// pieces. A smooth upload serves a flat draw too, as the section's stencil only counts.
    pub(super) fn cache(
        &mut self,
        device: &wgpu::Device,
        mesh: &Arc<Mesh>,
        splits: &[usize],
        normals: Option<&SmoothNormals>,
    ) -> usize {
        let key = Arc::as_ptr(mesh) as usize;
        if !self.holds(key, splits, normals.is_some()) {
            let pieces = pieces(device, mesh, splits, normals);
            self.hold(mesh, splits, normals.is_some(), pieces);
        }
        key
    }

    /// Whether the card holds the mesh cached under `key` broken at `splits`, and smooth
    /// where `smooth` asks: a smooth upload serves a flat draw too.
    pub(super) fn holds(&self, key: usize, splits: &[usize], smooth: bool) -> bool {
        self.meshes
            .get(&key)
            .is_some_and(|held| held.splits == splits && (held.smooth || !smooth))
    }

    /// Keeps `pieces`, `mesh` on the card, under the mesh's address.
    pub(super) fn hold(
        &mut self,
        mesh: &Arc<Mesh>,
        splits: &[usize],
        smooth: bool,
        pieces: Vec<Piece>,
    ) {
        self.uploaded_faces += mesh.faces.len();
        let held = CachedMesh {
            _mesh: Arc::clone(mesh),
            pieces,
            bounds: mesh.aabb(),
            splits: splits.to_vec(),
            smooth,
            drawn_at: web_time::Instant::now(),
        };
        self.meshes.insert(Arc::as_ptr(mesh) as usize, held);
    }
}
