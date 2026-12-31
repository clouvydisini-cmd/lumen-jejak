use super::*;

    #[test]
    fn box_builder_has_expected_vertex_count() {
        let mut b = Builder::new(vec3(0.3, 0.3, 0.3), &[]);
        b.box_shaded(vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0), Color::new(0.5, 0.5, 0.5, 1.0));
        // 6 sisi x 2 segitiga x 3 vertex.
        assert_eq!(b.vertex_count(), 36);
        assert_eq!(b.idx.len(), 36);
    }

    #[test]
    fn lighting_brightens_near_a_lamp() {
        let lamp = Light { pos: vec3(0.0, 1.0, 0.0), color: vec3(1.0, 1.0, 1.0), range: 8.0, power: 2.0 };
        let mut b = Builder::new(vec3(0.1, 0.1, 0.1), &[lamp]);
        let c = Color::new(0.5, 0.5, 0.5, 1.0);
        let near = b.shade(vec3(0.5, 0.0, 0.0), Vec3::Y, c)[0];
        let far = b.shade(vec3(7.5, 0.0, 0.0), Vec3::Y, c)[0];
        assert!(near > far, "dekat lampu harus lebih terang: {near} vs {far}");
    }

    #[test]
    fn dynamic_meshes_are_valid() {
        let m = crystal_mesh(0.3, 0.9, 0.4, Color::new(0.2, 0.7, 1.0, 1.0), Color::new(0.8, 1.0, 1.0, 1.0));
        assert_eq!(m.vertices.len(), 24);
        assert_eq!(m.indices.len(), 24);
        let r = ring_mesh(Vec3::ZERO, 1.0, 0.05, 0.3, 0.5, Color::new(1.0, 0.4, 0.8, 1.0));
        assert_eq!(r.vertices.len(), 40 * 6);
        let g = gate_mesh(2.4, -19.0, 0.0, 4.0, Color::new(0.3, 0.9, 1.0, 1.0));
        assert!(g.vertices.len() > 36);
        let empty = gate_mesh(2.4, -19.0, 3.98, 4.0, Color::new(0.3, 0.9, 1.0, 1.0));
        assert_eq!(empty.vertices.len(), 0);
    }
