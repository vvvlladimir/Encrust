//! A model painted into parts drawn as its patches, capped and drilled as itself.

use super::*;

/// `patches` level with the model `id`, each in a colour of its own.
fn painted(id: ObjectId, patches: &[Arc<Mesh>], drilled: bool) -> Painted {
    let patches = patches.iter().map(|mesh| FaceMark {
        mesh: Arc::clone(mesh),
        transform: Transform::default(),
        colour: theme::scene().painted,
    });
    Painted {
        id,
        patches: patches.collect(),
        drilled,
    }
}

#[test]
fn a_painted_model_is_drawn_as_its_patches_alone_and_capped_as_itself() {
    let mut scene = a_closed_box();
    let id = scene.objects()[0].id;
    let patches = [0, 1].map(|_| Arc::new(core_geometry::cuboid(Vec3::ZERO, Vec3::ONE)));
    let painted = painted(id, &patches, true);
    let shading = Shading {
        painted: Some(&painted),
        ..Shading::default()
    };

    let draws = Draws::of(&scene, &shading, SupportsView::default());
    let drawn: Vec<_> = draws.models.iter().map(|draw| &draw.mesh).collect();
    assert_eq!(drawn.len(), 2, "no model under its paint");
    assert!((drawn.iter().zip(&patches)).all(|(drawn, patch)| Arc::ptr_eq(drawn, patch)));
    assert!(Arc::ptr_eq(&draws.solids[0].mesh, &scene.objects()[0].mesh));

    scene.get_mut(id).expect("the box is there").visible = false;
    let hidden = Draws::of(&scene, &shading, SupportsView::default());
    assert!(hidden.models.is_empty(), "its paint is hidden with it");
}

#[test]
fn a_model_painted_on_its_own_faces_has_its_holes_cut_by_the_shader() {
    let (scene, id) = drilled_box();
    let patch = [Arc::clone(&scene.objects()[0].mesh)];
    let cuts = |drilled| {
        let painted = painted(id, &patch, drilled);
        let shading = Shading {
            painted: Some(&painted),
            ..Shading::default()
        };
        Draws::of(&scene, &shading, SupportsView::default())
            .cuts
            .len()
    };

    assert_eq!(cuts(true), 0, "the patches have the hole already");
    assert_eq!(cuts(false), 1);
}
