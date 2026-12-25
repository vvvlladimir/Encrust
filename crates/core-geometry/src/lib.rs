//! Types are plain data, operations free functions; `glam` vectors, see ADR 0003.

mod buckets;
mod bvh;
mod canonical;
mod clip;
mod closest;
mod cut_surface;
mod directions;
mod faults;
#[cfg(test)]
mod fixtures;
mod hash;
mod hull;
mod intersect;
mod mend;
mod mesh;
mod orient;
mod polyline;
mod primitives;
mod prominence;
mod ray;
mod region;
mod repair;
mod ring;
mod section;
mod settle;
mod sever;
mod smooth;
mod split;
mod surface_path;
mod topology;
mod transform;
mod tree;
mod triangle;
mod triangulate;
mod uv;
mod validate;
mod weld;
mod winding;

pub use buckets::{Buckets, cell_of_point, cells_around};
pub use bvh::Bvh;
pub use canonical::in_canonical_order;
pub use clip::{Cut, Plane, axes_across, cut, toward_nearest_axis};
pub use closest::{
    ClosestPoint, closest_point, point_aabb_squared, point_triangle, segment_segment_squared,
};
pub use cut_surface::{
    CutLine, CutLineError, Cutter, LineShape, faces_on, knife_cutter, through_cutter,
};
pub use directions::sphere_directions;
pub use faults::{Faults, faults};
pub use hash::{FastHasher, FastMap, FastSet};
pub use hull::{convex_hull, fitting_turn};
pub use intersect::{Crossing, PlacedMesh, placed_crossings, self_intersections};
pub use mend::{MendMethod, MendSettings, Mended, mend};
pub use mesh::{Mesh, aabb_of, aabb_union, triangle_aabb};
pub use orient::{Orientation, orient_outward};
pub use polyline::{loop_vector_area, polyline_length_mm, spaced_along};
pub use primitives::{
    ball, cuboid, cylinder, extrude, oriented_box, prism, revolve, roughened, segments_for, turns,
};
pub use prominence::Prominence;
pub use ray::{
    PlacedHit, Ray, RayHit, ray_aabb, ray_triangle, raycast, raycast_placed, raycast_placed_within,
};
pub use region::Region;
pub use repair::{
    BridgeError, DEFAULT_SEAM_TOLERANCE, DEFAULT_SMALLEST_SHELL_MM2, Filled, Shell, Stitched,
    bridge, collapse_flat_faces, drop_small_shells, fill_holes, fill_holes_within, flip_faces,
    list_shells, remove_duplicate_faces, remove_faces, remove_shells, stitch_seams,
};
pub use ring::{ring_area, ring_contains};
pub use settle::{Settled, settle};
pub use sever::{SeverError, Severed, severed};
pub use smooth::{SmoothNormals, smooth_normals};
pub use split::{split, split_at_edges};
pub use surface_path::{SurfacePath, SurfacePathError, SurfacePoint, WalkWatch, surface_path};
pub use topology::{Adjacency, Components};
pub use transform::{
    Transform, center_over_area, center_over_plate, drop_to_plate, lift_over_plate, placed_aabb,
    smallest_scale, transform_mesh,
};
pub use triangle::Triangle;
pub use triangulate::triangulate;
pub use uv::{Heightmap, Mapping, UvMap};
pub use validate::{MeshDiagnostics, center_of_mass, diagnose, signed_volume, signed_volume_x6};
pub use weld::{DEFAULT_WELD_TOLERANCE, Welded, point_key, weld};
pub use winding::{Winding, solid_angle, winding_number};

pub use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

/// The maths library itself, for the corners it covers that this crate does not wrap,
/// such as `glam::camera` for view and projection matrices.
pub use glam;
pub use parry3d::bounding_volume::{Aabb, BoundingVolume};

/// Scalar type used across the whole pipeline.
pub type Scalar = f32;
