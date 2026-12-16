//! The buffers under the viewport: one that grows as a frame needs it, and a mesh cut
//! into pieces the card will take (ADR 0070).

use std::ops::Range;

use bytemuck::Pod;
use core_geometry::{Mesh, SmoothNormals};
use rayon::prelude::*;

use crate::render::vertex::{ModelVertex, indexed_vertices, lead_last, smooth_vertices};

use super::*;

const INITIAL_CAPACITY_BYTES: u64 = 4096;

/// One buffer of a cached mesh, and the faces of that mesh it holds. A draw asking for
/// part of a mesh takes the pieces that fall inside it, which is why `pieces` breaks at
/// the ends of that part as well as at the card's ceiling.
pub(super) struct Piece {
    pub(super) vertices: wgpu::Buffer,
    pub(super) indices: wgpu::Buffer,
    pub(super) index_count: u32,
    pub(super) faces: Range<usize>,
}

/// A vertex buffer that grows to fit whatever the frame needs and never shrinks.
pub(super) struct DynamicBuffer {
    pub(super) buffer: wgpu::Buffer,
    pub(super) capacity_bytes: u64,
    pub(super) label: &'static str,
}

impl DynamicBuffer {
    pub(super) fn new(device: &wgpu::Device, label: &'static str) -> Self {
        Self {
            buffer: allocate(device, label, INITIAL_CAPACITY_BYTES),
            capacity_bytes: INITIAL_CAPACITY_BYTES,
            label,
        }
    }

    pub(super) fn write<T: Pod>(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &[T]) {
        let bytes = bytemuck::cast_slice(data);
        if bytes.is_empty() {
            return;
        }
        if bytes.len() as u64 > self.capacity_bytes {
            self.capacity_bytes = (bytes.len() as u64).next_power_of_two();
            self.buffer = allocate(device, self.label, self.capacity_bytes);
        }
        queue.write_buffer(&self.buffer, 0, bytes);
    }
}

fn allocate(device: &wgpu::Device, label: &'static str, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// A mesh in as few buffers as the card's own ceiling allows.
///
/// Laid out a piece at a time as well as uploaded a piece at a time: a cavity of eleven
/// million triangles is hundreds of megabytes even shared, and holding all of it to hand
/// one buffer over is the same wall from the other side.
/// Faces a piece holds at most, so a heavy mesh is cut on every core at once and a piece
/// is never the whole of a stall.
const BAKED_FACES: usize = 1 << 18;

/// One piece's vertices and indices, built off the card and not yet on it.
pub(super) struct Baked {
    vertices: Vec<ModelVertex>,
    indices: Vec<u32>,
    pub(super) faces: Range<usize>,
}

/// How a card takes its pieces: how many faces fit one, and whether it reads a flat input
/// off a face's last corner, as GL does.
#[derive(Clone, Copy)]
pub(super) struct Cutting {
    faces_per_piece: usize,
    leads_last: bool,
}

impl Cutting {
    pub(super) fn of(device: &wgpu::Device) -> Self {
        let ceiling = device.limits().max_buffer_size as usize / size_of::<ModelVertex>();
        Self {
            faces_per_piece: (ceiling / 3).clamp(1, BAKED_FACES),
            leads_last: device.adapter_info().backend == wgpu::Backend::Gl,
        }
    }

    /// A card with room for any piece that reads a face's first corner.
    #[cfg(test)]
    pub(super) fn roomy() -> Self {
        Self {
            faces_per_piece: BAKED_FACES,
            leads_last: false,
        }
    }
}

pub(super) fn pieces(
    device: &wgpu::Device,
    mesh: &Mesh,
    splits: &[usize],
    smooth: Option<&SmoothNormals>,
) -> Vec<Piece> {
    upload_baked(device, bake(mesh, splits, smooth, Cutting::of(device)))
}

/// `mesh` cut into pieces no `splits` falls inside, each built on its own core.
pub(super) fn bake(
    mesh: &Mesh,
    splits: &[usize],
    smooth: Option<&SmoothNormals>,
    cutting: Cutting,
) -> Vec<Baked> {
    ranges(mesh.faces.len(), splits, cutting.faces_per_piece)
        .into_par_iter()
        .map(|faces| {
            let (vertices, indices) = if let Some(smooth) = smooth {
                smooth_vertices(mesh, smooth, faces.clone())
            } else {
                let (vertices, mut indices) = indexed_vertices(mesh, faces.clone());
                if cutting.leads_last {
                    lead_last(&mut indices);
                }
                (vertices, indices)
            };
            Baked {
                vertices,
                indices,
                faces,
            }
        })
        .filter(|baked| !baked.indices.is_empty())
        .collect()
}

/// `faces` faces in ranges of at most `per_piece`, broken at every split inside them.
fn ranges(faces: usize, splits: &[usize], per_piece: usize) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut first = 0;
    while first < faces {
        let ceiling = (first + per_piece).min(faces);
        let last = splits
            .iter()
            .copied()
            .filter(|split| (first + 1..ceiling).contains(split))
            .min()
            .unwrap_or(ceiling);
        ranges.push(first..last);
        first = last;
    }
    ranges
}

/// Puts what `bake` built on the card.
pub(super) fn upload_baked(device: &wgpu::Device, baked: Vec<Baked>) -> Vec<Piece> {
    baked
        .into_iter()
        .map(|baked| Piece {
            vertices: upload(device, "viewport_mesh", &baked.vertices),
            indices: upload_as(
                device,
                "viewport_mesh_indices",
                &baked.indices,
                wgpu::BufferUsages::INDEX,
            ),
            index_count: baked.indices.len() as u32,
            faces: baked.faces,
        })
        .collect()
}

pub(super) fn upload<T: Pod>(
    device: &wgpu::Device,
    label: &'static str,
    data: &[T],
) -> wgpu::Buffer {
    upload_as(device, label, data, wgpu::BufferUsages::VERTEX)
}

fn upload_as<T: Pod>(
    device: &wgpu::Device,
    label: &'static str,
    data: &[T],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: bytemuck::cast_slice(data),
        usage,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mesh_is_cut_into_pieces_no_larger_than_asked_and_broken_at_every_split() {
        let ranges = ranges(10, &[3, 4], 4);
        assert_eq!(ranges, [0..3, 3..4, 4..8, 8..10]);
    }
}
