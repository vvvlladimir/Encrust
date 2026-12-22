//! What a run holds at its peak, by layers drawn at once, on the widest panel shipped. The
//! figures `Run::peak_bytes` and `Plate::fits_to_bake` are fitted to; see `docs/design/slice-memory.md`.

#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::{Read, Result, Seek, SeekFrom, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use core_engine::{Cutting, Model, Plate, Run};
use core_format::ExposurePlan;
use core_geometry::{Mesh, Scalar, Transform, Vec3, ball, cuboid, transform_mesh};
use core_pipeline::{PanelOverrides, SlicedFormat};
use printer_profiles::{Catalogue, EdgeSmoothing, MaterialProfile};

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let live = LIVE.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
        PEAK.fetch_max(live, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// A file that keeps nothing: the browser's goes to private storage, not to memory.
#[derive(Default)]
struct Nowhere {
    at: u64,
    end: u64,
}

impl Write for Nowhere {
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        self.at += bytes.len() as u64;
        self.end = self.end.max(self.at);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Read for Nowhere {
    fn read(&mut self, bytes: &mut [u8]) -> Result<usize> {
        let read = (self.end - self.at).min(bytes.len() as u64);
        self.at += read;
        Ok(read as usize)
    }
}

impl Seek for Nowhere {
    fn seek(&mut self, to: SeekFrom) -> Result<u64> {
        self.at = match to {
            SeekFrom::Start(at) => at,
            SeekFrom::End(by) => self.end.saturating_add_signed(by),
            SeekFrom::Current(by) => self.at.saturating_add_signed(by),
        };
        Ok(self.at)
    }
}

/// `across` by `deep` copies of `mesh`, `pitch_mm` apart, standing on the plate.
fn rows(mesh: Mesh, across: usize, deep: usize, pitch_mm: Scalar) -> Vec<Model> {
    let mesh = Arc::new(mesh);
    (0..across * deep)
        .map(|copy| {
            let (column, row) = (copy % across, copy / across);
            let at = Vec3::new(column as Scalar, row as Scalar, 0.0) * pitch_mm
                + Vec3::new(pitch_mm, pitch_mm, 0.0);
            Model::placed(Arc::clone(&mesh), Transform::from_translation(at))
        })
        .collect()
}

/// `models` as one mesh, so that no two are cut as copies.
fn merged(models: &[Model]) -> Vec<Model> {
    let mut whole = Mesh::default();
    for model in models {
        whole.append(&transform_mesh(&model.mesh, model.transform));
    }
    vec![Model::placed(Arc::new(whole), Transform::default())]
}

/// The same bodies standing as supports, beside a cube that is the model.
fn as_supports(models: &[Model]) -> Vec<Model> {
    let cube = cuboid(Vec3::ZERO, Vec3::ONE);
    let mut model = Model::placed(Arc::new(cube), Transform::default());
    model.supports = merged(models).into_iter().map(|whole| whole.mesh).collect();
    vec![model]
}

fn plate(models: Vec<Model>, edges: EdgeSmoothing, raster_window: usize) -> Plate {
    let catalogue = Catalogue::bundled().expect("the shipped profiles parse");
    let material = MaterialProfile::default();
    Plate {
        models,
        printer: catalogue
            .shipped_printer("elegoo-saturn-4-ultra-16k")
            .expect("the printer is shipped"),
        panel: PanelOverrides::of(edges, &material),
        material,
        cutting: Cutting::uniform(0.05),
        exposure: ExposurePlan::default(),
        remove_islands: false,
        hanging_passes: 0,
        format: SlicedFormat::Goo,
        raster_window,
        created_unix_s: 0,
    }
}

/// What a run took: live bytes before it, once baked, and at both peaks.
fn measure(name: &str, asked: &Plate) {
    let before = LIVE.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let run = Run::of(asked).expect("the plate has geometry");
    let baked = LIVE.load(Ordering::Relaxed);
    let baking = PEAK.load(Ordering::Relaxed) - before;
    let told_baking = asked
        .fits_to_bake(0)
        .expect_err("nothing bakes in no memory");
    let window = asked.raster_window;
    let told = run.peak_bytes(window);

    PEAK.store(LIVE.load(Ordering::Relaxed), Ordering::Relaxed);
    let started = std::time::Instant::now();
    run.write("plate", &mut Nowhere::default(), &mut ())
        .expect("the stack writes");
    let writing = PEAK.load(Ordering::Relaxed) - baked;
    println!(
        "{name} | {:.0} / {:.0} | {window} | {:.0} / {:.0} | {:.2}",
        told_baking.needs_bytes as f64 / 1e6,
        baking as f64 / 1e6,
        told as f64 / 1e6,
        writing as f64 / 1e6,
        started.elapsed().as_secs_f64(),
    );
}

fn main() {
    let standing =
        |radius: Scalar, rings, segments| ball(Vec3::Z * radius, radius, rings, segments);
    let pillars = rows(ball(Vec3::Z * 0.5, 0.5, 12, 24), 120, 75, 1.6);
    let sharp = EdgeSmoothing::default();
    let blurred = EdgeSmoothing {
        blur_px: 4,
        ..sharp
    };
    let stepped = EdgeSmoothing {
        smooth_layer_steps: true,
        ..sharp
    };
    let one = rows(standing(50.0, 500, 1000), 1, 1, 60.0);
    let balls = rows(standing(4.0, 60, 60), 20, 10, 10.0);
    let few = balls[..20].to_vec();
    let slab = cuboid(Vec3::ZERO, Vec3::new(200.0, 110.0, 5.0));
    let cases = [
        ("ball, 998k faces", one, sharp),
        ("200 balls, one mesh", merged(&balls), sharp),
        ("20 balls, steps dimmed", few.clone(), stepped),
        ("20 balls, blurred", few, blurred),
        ("200 balls", balls, sharp),
        ("slab, 200 x 110", rows(slab, 1, 1, 5.0), sharp),
        ("9000 pillars, one mesh", merged(&pillars), sharp),
        ("9000 pillars, supports", as_supports(&pillars), sharp),
        ("9000 pillars", pillars, sharp),
    ];
    println!("plate | baking, told / took MB | at once | writing, told / took MB | s");
    for (name, models, edges) in cases {
        for window in [1, 7] {
            measure(name, &plate(models.clone(), edges, window));
        }
    }
}
