// Vendored from foxtrot (https://github.com/Formlabs/foxtrot), triangulate/src/triangulate.rs,
// rev 69fb376. Copyright (c) 2021 Formlabs. Licensed under the MIT License or the Apache License,
// Version 2.0, at your option. Modified for Vitrine (see NOTICE).

use std::collections::{HashMap, HashSet};
use std::convert::TryInto;

use nalgebra_glm as glm;
use glm::{DVec2, DVec3, DVec4, DMat4, U32Vec3};
use log::{info, warn, error};


use step::{
    ap214, ap214::*, step_file::{FromEntity, StepFile}, id::Id, ap214::Entity,
};
use crate::triangulate::{
    Error,
    curve::Curve,
    mesh, mesh::{Mesh, Triangle},
    stats::Stats,
    surface::Surface
};
use nurbs::{BSplineSurface, SampledCurve, SampledSurface, NURBSSurface, KnotVector};

/// Vitrine: refinement limits per face, so a degenerate face cannot run away.
const MAX_REFINE_ROUNDS: usize = 24;
const MAX_FACE_POINTS: usize = 200_000;

/// Vitrine: constrained Delaunay triangulation of a face's 2D points with spade, whose exact
/// predicates and non-panicking constraint API replace foxtrot's `cdt` (whose assertions fire on
/// the near-degenerate points refinement makes, and a panic aborts a wasm plug-in). Refinement
/// inserts into it in place instead of triangulating the face again each round.
struct FaceCdt {
    cdt: spade::ConstrainedDelaunayTriangulation<spade::Point2<f64>>,
    /// spade vertex index → index into the face's points (the first one inserted there).
    index: Vec<usize>,
}

impl FaceCdt {
    fn new(pts: &[(f64, f64)], edges: &[(usize, usize)]) -> Result<Self, String> {
        let mut me = Self { cdt: Default::default(), index: Vec::new() };
        let handles = pts.iter().enumerate()
            .map(|(i, &p)| me.insert(i, p))
            .collect::<Result<Vec<_>, _>>()?;
        // A seam walked out and back (a full cylinder unrolled to a ring) is a cut with the face
        // on both sides, not an outline: an edge used an even number of times is left out.
        let mut uses: HashMap<(usize, usize), usize> = HashMap::new();
        for &(a, b) in edges {
            let (ha, hb) = (handles[a].index(), handles[b].index());
            *uses.entry((ha.min(hb), ha.max(hb))).or_default() += 1;
        }
        for &(a, b) in edges {
            let (ha, hb) = (handles[a], handles[b]);
            if ha == hb || uses[&(ha.index().min(hb.index()), ha.index().max(hb.index()))] % 2 == 0 {
                continue;
            }
            if !me.cdt.can_add_constraint(ha, hb) {
                return Err("CrossingFixedEdge".into());
            }
            me.cdt.add_constraint(ha, hb);
        }
        Ok(me)
    }

    /// Adds point `i` of the face; a point already there keeps its first index.
    fn insert(&mut self, i: usize, (x, y): (f64, f64))
        -> Result<spade::handles::FixedVertexHandle, String>
    {
        use spade::Triangulation;
        let h = self.cdt.insert(spade::Point2::new(x, y)).map_err(|e| format!("{:?}", e))?;
        if self.index.len() < self.cdt.num_vertices() {
            self.index.resize(self.cdt.num_vertices(), usize::MAX);
        }
        if self.index[h.index()] == usize::MAX {
            self.index[h.index()] = i;
        }
        Ok(h)
    }

    /// The triangles inside the outline (an odd number of outline edges away from the outside),
    /// as point indices, counter-clockwise.
    fn triangles(&self) -> Vec<(usize, usize, usize)> {
        use spade::Triangulation;
        let cdt = &self.cdt;
        let mut depth = vec![u32::MAX; cdt.num_all_faces()];
        let mut queue = std::collections::VecDeque::new();
        for e in cdt.convex_hull() {
            for (edge, face) in [(e, e.face()), (e.rev(), e.rev().face())] {
                if let Some(f) = face.as_inner() {
                    if depth[f.fix().index()] == u32::MAX {
                        depth[f.fix().index()] = u32::from(cdt.is_constraint_edge(edge.as_undirected().fix()));
                        queue.push_back(f.fix());
                    }
                }
            }
        }
        while let Some(f) = queue.pop_front() {
            let d = depth[f.index()];
            for e in cdt.face(f).adjacent_edges() {
                if let Some(n) = e.rev().face().as_inner() {
                    if depth[n.fix().index()] == u32::MAX {
                        depth[n.fix().index()] = d + u32::from(cdt.is_constraint_edge(e.as_undirected().fix()));
                        queue.push_back(n.fix());
                    }
                }
            }
        }
        cdt.inner_faces()
            .filter(|f| depth[f.fix().index()] % 2 == 1)
            .map(|f| {
                let [a, b, c] = f.vertices().map(|v| self.index[v.fix().index()]);
                (a, b, c)
            })
            .collect()
    }
}

/// Vitrine: the largest angle between any two of a triangle's corner normals (radians).
fn max_normal_angle(n: [DVec3; 3]) -> f64 {
    let angle = |a: DVec3, b: DVec3| if a.norm() > 0.0 && b.norm() > 0.0 { a.angle(&b) } else { 0.0 };
    angle(n[0], n[1]).max(angle(n[1], n[2])).max(angle(n[0], n[2]))
}

/// `TransformStack` is a mapping of representations to transformed children.
type TransformStack<'a> =
    HashMap<Representation<'a>, Vec<(Representation<'a>, DMat4)>>;
fn build_transform_stack<'a>(s: &'a StepFile, flip: bool) -> TransformStack<'a> {
    // Store a map of parent -> (child, transform)
    let mut transform_stack: HashMap<_, Vec<_>> = HashMap::new();
    for r in s.0.iter()
        .filter_map(|e|
            RepresentationRelationshipWithTransformation_::try_from_entity(e))
    {
        let (a, b) = if flip {
            (r.rep_2, r.rep_1)
        } else {
            (r.rep_1, r.rep_2)
        };
        let mut mat = item_defined_transformation(s, r.transformation_operator.cast());
        if flip {
            mat = mat.try_inverse().expect("Could not invert transform matrix");
        }

        transform_stack.entry(b)
            .or_default()
            .push((a, mat));
    }
    transform_stack
}

fn transform_stack_roots<'a>(transform_stack: &TransformStack<'a>) -> Vec<Representation<'a>> {
    let children: HashSet<_> = transform_stack
        .values()
        .flat_map(|v| v.iter())
        .map(|v| v.0)
        .collect();
    transform_stack
        .keys()
        .filter(|k| !children.contains(k))
        .copied()
        .collect()
}

/// Vitrine: a node of the assembly tree: a part or sub-assembly placed in its parent.
pub struct Part {
    pub name: String,
    /// Placement in the parent node (file units).
    pub transform: DMat4,
    pub children: Vec<usize>,
    /// Indices into `Model::meshes`; a part placed several times shares its meshes.
    pub meshes: Vec<usize>,
}

/// Vitrine: one solid or surface body, meshed in its part's coordinates.
pub struct BodyMesh {
    pub mesh: Mesh,
    /// The colour the file gives the body, if any (linear 0..1 as stored in the file).
    pub color: Option<DVec3>,
}

/// Vitrine: the whole file as a tree of parts (foxtrot merged everything into one mesh).
#[derive(Default)]
pub struct Model {
    pub parts: Vec<Part>,
    pub roots: Vec<usize>,
    pub meshes: Vec<BodyMesh>,
    pub stats: Stats,
}

pub fn triangulate(s: &StepFile) -> Model {
    let styled_items: Vec<_> = s.0.iter()
        .filter_map(|e| MechanicalDesignGeometricPresentationRepresentation_::try_from_entity(e))
        .flat_map(|m| m.items.iter())
        .filter_map(|item| s.entity(item.cast::<StyledItem_>()))
        .collect();
    let brep_colors: HashMap<usize, DVec3> = styled_items.iter()
        .filter_map(|styled|
            if styled.styles.len() != 1 {
                None
            } else {
                presentation_style_color(s, styled.styles[0])
                    .map(|c| (styled.item.0, c))
            })
        .collect();

    // Store a map of parent -> (child, transform)
    let mut transform_stack = build_transform_stack(s, false);
    let mut roots = transform_stack_roots(&transform_stack);
    // The transformation graph isn't directional (because STEP is a Good File
    // Format), so if it's got more than one root, assume it's backwards.
    if roots.len() > 1 {
        info!("Flipping transform stack");
        transform_stack = build_transform_stack(s, true);
        roots = transform_stack_roots(&transform_stack);
    }
    roots.sort_by_key(|r| r.0);

    // Store a map of ShapeRepresentationRelationships, which some models
    // use to map from axes to specific instances
    let mut shape_rep_relationship: HashMap<usize, Vec<usize>> = HashMap::new();
    for (r1, r2) in s.0.iter()
        .filter_map(|e| ShapeRepresentationRelationship_::try_from_entity(e))
        .map(|e| (e.rep_1.0, e.rep_2.0))
    {
        shape_rep_relationship.entry(r1).or_default().push(r2);
    }

    let names = product_names(s);
    let mut b = Builder {
        s, colors: &brep_colors, transform_stack: &transform_stack,
        srr: &shape_rep_relationship, names: &names,
        model: Model::default(), brep_mesh: HashMap::new(),
    };
    for root in &roots {
        let node = b.part(root.0, DMat4::identity(), 0);
        b.model.roots.push(node);
    }

    // A file without placements (a single part): one node holding every body.
    if b.model.meshes.is_empty() {
        b.model = Model::default();
        b.brep_mesh.clear();
        let name = names.values().next().cloned().unwrap_or_else(|| "Model".into());
        let mut meshes = Vec::new();
        for (i, e) in s.0.iter().enumerate() {
            if matches!(e, Entity::ManifoldSolidBrep(_) | Entity::BrepWithVoids(_)
                | Entity::ShellBasedSurfaceModel(_))
            {
                meshes.extend(b.body(i));
            }
        }
        b.model.parts.push(Part { name, transform: DMat4::identity(), children: vec![], meshes });
        b.model.roots.push(0);
    }

    let model = b.model;
    info!("num_shells: {}", model.stats.num_shells);
    info!("num_faces: {}", model.stats.num_faces);
    info!("num_errors: {}", model.stats.num_errors);
    model
}

/// Vitrine: builds the part tree from the representation graph.
struct Builder<'a, 'b> {
    s: &'b StepFile<'a>,
    colors: &'b HashMap<usize, DVec3>,
    transform_stack: &'b TransformStack<'a>,
    srr: &'b HashMap<usize, Vec<usize>>,
    names: &'b HashMap<usize, String>,
    model: Model,
    brep_mesh: HashMap<usize, usize>,
}

impl<'a, 'b> Builder<'a, 'b> {
    /// Adds the node for representation `rep`, placed by `transform`, with its sub-tree.
    fn part(&mut self, rep: usize, transform: DMat4, depth: usize) -> usize {
        let index = self.model.parts.len();
        let name = self.names.get(&rep).cloned()
            .or_else(|| representation_name(self.s, rep))
            .unwrap_or_else(|| format!("Part {}", index + 1));
        self.model.parts.push(Part { name, transform, children: vec![], meshes: vec![] });
        if depth > 64 {
            warn!("Assembly deeper than 64 levels; stopping");
            return index;
        }
        let mut meshes = Vec::new();
        self.collect_bodies(rep, &mut meshes, depth);
        self.model.parts[index].meshes = meshes;
        let children = self.transform_stack.iter()
            .find(|(k, _)| k.0 == rep)
            .map(|(_, v)| v.iter().map(|(c, m)| (c.0, *m)).collect::<Vec<_>>())
            .unwrap_or_default();
        for (child, mat) in children {
            let c = self.part(child, mat, depth + 1);
            self.model.parts[index].children.push(c);
        }
        index
    }

    /// The bodies of `rep` and of the representations it shares placement with.
    fn collect_bodies(&mut self, rep: usize, out: &mut Vec<usize>, depth: usize) {
        let items: Vec<usize> = match &self.s.0[rep] {
            Entity::AdvancedBrepShapeRepresentation(b) => b.items.iter().map(|i| i.0).collect(),
            Entity::ShapeRepresentation(b) => b.items.iter().map(|i| i.0).collect(),
            Entity::ManifoldSurfaceShapeRepresentation(b) => b.items.iter().map(|i| i.0).collect(),
            e => {
                warn!("Could not get shape from {:?}", e);
                vec![]
            }
        };
        for i in items {
            out.extend(self.body(i));
        }
        if depth < 64 {
            for child in self.srr.get(&rep).cloned().unwrap_or_default() {
                self.collect_bodies(child, out, depth + 1);
            }
        }
    }

    /// Meshes the body entity `id` once; None when it is not a body.
    fn body(&mut self, id: usize) -> Option<usize> {
        if let Some(&m) = self.brep_mesh.get(&id) {
            return Some(m);
        }
        let s = self.s;
        let mut mesh = Mesh::default();
        let stats = &mut self.model.stats;
        match &s.0[id] {
            Entity::ManifoldSolidBrep(b) => closed_shell(s, b.outer, &mut mesh, stats),
            Entity::ShellBasedSurfaceModel(b) =>
                for v in &b.sbsm_boundary {
                    shell(s, *v, &mut mesh, stats);
                },
            // TODO (foxtrot): handle voids
            Entity::BrepWithVoids(b) => closed_shell(s, b.outer, &mut mesh, stats),
            Entity::Axis2Placement3d(_) => return None,
            e => {
                warn!("Skipping {:?} (not a known solid)", e);
                return None;
            }
        }
        let index = self.model.meshes.len();
        self.model.meshes.push(BodyMesh { mesh, color: self.colors.get(&id).copied() });
        self.brep_mesh.insert(id, index);
        Some(index)
    }
}

/// Vitrine: representation id → name of the product it is the shape of.
fn product_names(s: &StepFile) -> HashMap<usize, String> {
    s.0.iter()
        .filter_map(|e| ShapeDefinitionRepresentation_::try_from_entity(e))
        .filter_map(|sdr| {
            let pds = s.entity(sdr.definition.cast::<ProductDefinitionShape_>())?;
            let pd = s.entity(pds.definition.cast::<ProductDefinition_>())?;
            let pdf = s.entity(pd.formation)?;
            let product = s.entity(pdf.of_product)?;
            let name = decode_step_string(product.name.0);
            (!name.trim().is_empty()).then(|| (sdr.used_representation.0, name))
        })
        .collect()
}

fn representation_name(s: &StepFile, rep: usize) -> Option<String> {
    let name = match &s.0[rep] {
        Entity::AdvancedBrepShapeRepresentation(b) => b.name.0,
        Entity::ShapeRepresentation(b) => b.name.0,
        Entity::ManifoldSurfaceShapeRepresentation(b) => b.name.0,
        _ => return None,
    };
    let name = decode_step_string(name);
    (!name.trim().is_empty()).then_some(name)
}

/// Vitrine: decodes STEP string escapes: `''`, `\X2\…\X0\` (UTF-16 hex), `\X\hh` (ISO 8859-1).
pub fn decode_step_string(raw: &str) -> String {
    let raw = raw.replace("''", "'");
    let mut out = String::new();
    let mut rest = raw.as_str();
    while let Some(i) = rest.find('\\') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        if let Some(body) = tail.strip_prefix("\\X2\\") {
            let end = body.find("\\X0\\").unwrap_or(body.len());
            let units: Vec<u16> = body[..end].as_bytes().chunks(4)
                .filter_map(|c| u16::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok())
                .collect();
            out.push_str(&String::from_utf16_lossy(&units));
            rest = body.get(end + 4..).unwrap_or("");
        } else if let Some(body) = tail.strip_prefix("\\X\\") {
            match body.get(..2).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                Some(b) => { out.push(b as char); rest = &body[2..]; }
                None => { out.push('\\'); rest = &tail[1..]; }
            }
        } else {
            out.push('\\');
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    out
}

fn item_defined_transformation(s: &StepFile, t: Id<ItemDefinedTransformation_>) -> DMat4 {
    let i = s.entity(t).expect("Could not get ItemDefinedTransform");

    let (location, axis, ref_direction) = axis2_placement_3d(s,
        i.transform_item_1.cast());
    let t1 = Surface::make_affine_transform(axis,
        ref_direction,
        axis.cross(&ref_direction),
        location);

    let (location, axis, ref_direction) = axis2_placement_3d(s,
        i.transform_item_2.cast());
    let t2 = Surface::make_affine_transform(axis,
        ref_direction,
        axis.cross(&ref_direction),
        location);

    t2 * t1.try_inverse().expect("Could not invert transform matrix")
}

fn presentation_style_color(s: &StepFile, p: PresentationStyleAssignment)
    -> Option<DVec3>
{
    // AAAAAHHHHH
    s.entity(p)
        .and_then(|p: &PresentationStyleAssignment_| {
                let mut surf = p.styles.iter().filter_map(|y| {
                    // This is an ambiguous parse, so we hard-code the first
                    // Entity item in the enum
                    use PresentationStyleSelect::PreDefinedPresentationStyle;
                    if let PreDefinedPresentationStyle(u) = y {
                        s.entity(u.cast::<SurfaceStyleUsage_>())
                    } else {
                        None
                    }});
                let out = surf.next();
                out
            })
        .and_then(|surf: &SurfaceStyleUsage_|
            s.entity(surf.style.cast::<SurfaceSideStyle_>()))
        .and_then(|surf: &SurfaceSideStyle_| if surf.styles.len() != 1 {
                None
            } else {
                s.entity(surf.styles[0].cast::<SurfaceStyleFillArea_>())
            })
        .map(|surf: &SurfaceStyleFillArea_|
            s.entity(surf.fill_area).expect("Could not get fill_area"))
        .and_then(|fill: &FillAreaStyle_| if fill.fill_styles.len() != 1 {
                None
            } else {
                s.entity(fill.fill_styles[0].cast::<FillAreaStyleColour_>())
            })
        .and_then(|f: &FillAreaStyleColour_|
            s.entity(f.fill_colour.cast::<ColourRgb_>()))
        .map(|c| DVec3::new(c.red, c.green, c.blue))
}

fn cartesian_point(s: &StepFile, a: Id<CartesianPoint_>) -> DVec3 {
    let p = s.entity(a).expect("Could not get cartesian point");
    DVec3::new(p.coordinates[0].0, p.coordinates[1].0, p.coordinates[2].0)
}

fn direction(s: &StepFile, a: Direction) -> DVec3 {
    let p = s.entity(a).expect("Could not get cartesian point");
    DVec3::new(p.direction_ratios[0],
               p.direction_ratios[1],
               p.direction_ratios[2])
}

fn axis2_placement_3d(s: &StepFile, t: Id<Axis2Placement3d_>) -> (DVec3, DVec3, DVec3) {
    let a = s.entity(t).expect("Could not get Axis2Placement3d");
    let location = cartesian_point(s, a.location);
    // TODO: this doesn't necessarily match the behavior of `build_axes`
    let axis = direction(s, a.axis.expect("Missing axis"));
    let ref_direction = match a.ref_direction {
        None => DVec3::new(1.0, 0.0, 0.0),
        Some(r) => direction(s, r),
    };
    (location, axis, ref_direction)
}

fn shell(s: &StepFile, c: Shell, mesh: &mut Mesh, stats: &mut Stats) {
    match &s[c] {
        Entity::ClosedShell(_) => closed_shell(s, c.cast(), mesh, stats),
        Entity::OpenShell(_) => open_shell(s, c.cast(), mesh, stats),
        h => warn!("Skipping {:?} (unknown Shell type)", h),
    }
}

fn open_shell(s: &StepFile, c: OpenShell, mesh: &mut Mesh, stats: &mut Stats) {
    let cs = s.entity(c).expect("Could not get OpenShell");
    for face in &cs.cfs_faces {
        face_with_retry(s, face.cast(), mesh, stats);
    }
    stats.num_shells += 1;
}

fn closed_shell(s: &StepFile, c: ClosedShell, mesh: &mut Mesh, stats: &mut Stats) {
    let cs = s.entity(c).expect("Could not get ClosedShell");
    for face in &cs.cfs_faces {
        face_with_retry(s, face.cast(), mesh, stats);
    }
    stats.num_shells += 1;
}

/// Vitrine: meshes a face; when its outline cannot be triangulated (sparse boundary points can
/// cross after foxtrot maps them into 2D), tries again with half the deviation and angle, up to
/// three times. The retry only ever makes that face finer.
fn face_with_retry(s: &StepFile, f: AdvancedFace, mesh: &mut Mesh, stats: &mut Stats) {
    let limits = crate::triangulate::tolerance();
    for attempt in 0..4 {
        let (verts, tris, errors, faces) =
            (mesh.verts.len(), mesh.triangles.len(), stats.num_errors, stats.num_faces);
        match advanced_face(s, f, mesh, stats) {
            Err(err) => {
                error!("Failed to triangulate {:?}: {}", s[f], err);
                stats.num_errors += 1;
                break;
            }
            Ok(()) if stats.num_errors == errors || attempt == 3 => break,
            Ok(()) => {
                mesh.verts.truncate(verts);
                mesh.triangles.truncate(tris);
                stats.num_errors = errors;
                stats.num_faces = faces;
                let (d, a) = crate::triangulate::tolerance();
                crate::triangulate::set_tolerance(d / 2.0, a / 2.0);
            }
        }
    }
    crate::triangulate::set_tolerance(limits.0, limits.1);
}

fn advanced_face(s: &StepFile, f: AdvancedFace, mesh: &mut Mesh,
                 stats: &mut Stats) -> Result<(), Error>
{
    let face = s.entity(f).expect("Could not get AdvancedFace");
    stats.num_faces += 1;

    // Grab the surface, returning early if it's unimplemented
    let mut surf = get_surface(s, face.face_geometry)?;

    // This is the starting point at which we insert new vertices
    let offset = mesh.verts.len();

    // For each contour, project from 3D down to the surface, then
    // start collecting them as constrained edges for triangulation
    let mut edges = Vec::new();
    let v_start = mesh.verts.len();
    let mut num_pts = 0;
    for b in &face.bounds {
        let bound_contours = face_bound(s, *b)?;

        match bound_contours.len() {
            // We should always have non-zero items in the contour
            0 => panic!("Got empty contours for {:?}", face),

            // Special case for a single-vertex point, which shows up in
            // cones: we push it as a Steiner point, but without any
            // associated contours.
            1 => {
                num_pts += 1;
                mesh.verts.push(mesh::Vertex {
                    pos: bound_contours[0],
                    norm: DVec3::zeros(),
                    color: DVec3::new(0.0, 0.0, 0.0),
                });
            },

            // Default for lists of contour points
            _ => {
                // Record the initial point to close the loop
                let start = num_pts;
                for pt in bound_contours {
                    // The contour marches forward!
                    edges.push((num_pts, num_pts + 1));

                    // Also store this vertex in the 3D triangulation
                    mesh.verts.push(mesh::Vertex {
                        pos: pt,
                        norm: DVec3::zeros(),
                        color: DVec3::new(0.0, 0.0, 0.0),
                    });
                    num_pts += 1;
                }
                // The last point is a duplicate, because it closes the
                // contours, so we skip it here and reattach the contour to
                // the start.
                num_pts -= 1;
                mesh.verts.pop();

                // Close the loop by returning to the starting point
                edges.pop();
                edges.last_mut().unwrap().1 = start;
            }
        }
    }

    // We inject Stiner points based on the surface type to improve curvature,
    // e.g. for spherical sections.
    let mut pts = surf.lower_verts(&mut mesh.verts[v_start..])?;
    surf.add_steiner_points(&mut pts, &mut mesh.verts);

    // Vitrine: triangulate, then refine until every triangle stays within the max. deviation
    // of the surface and its corner normals within the max. angle: the surface point under each
    // triangle that breaks a limit is added and the face is triangulated again.
    let (deviation, angle) = crate::triangulate::tolerance();
    let aspect = surf.aspect_ratio();
    let mut triangles = None;
    let mut face_cdt = match FaceCdt::new(&pts, &edges) {
        Ok(c) => Some(c),
        Err(e) => {
            error!("Could not triangulate {}: {}", face.face_geometry.0, e);
            stats.num_errors += 1;
            None
        }
    };
    for round in 0..MAX_REFINE_ROUNDS {
        let Some(fc) = &mut face_cdt else { break };
        let t = fc.triangles();
        let mut added = 0;
        let mut worst: f64 = 0.0;
        let refine = round + 1 < MAX_REFINE_ROUNDS && pts.len() < MAX_FACE_POINTS;
        for &(a, b, c) in &t {
            let [va, vb, vc] = [a, b, c].map(|i| mesh.verts[offset + i]);
            let centroid = (va.pos + vb.pos + vc.pos) / 3.0;
            // The triangle's centre in the face's 2D space (spline v unscaled).
            let near = ((pts[a].0 + pts[b].0 + pts[c].0) / 3.0,
                        (pts[a].1 + pts[b].1 + pts[c].1) / 3.0 / aspect);
            // Splines: the surface at the triangle's own (u, v), no inversion that can wander
            // off; analytic surfaces: the closest surface point.
            let (q, uv) = if surf.is_spline() {
                let uv = DVec2::new(near.0, near.1);
                match surf.raise(uv) {
                    Some(q) => (q, uv),
                    None => continue,
                }
            } else {
                let Some(q) = surf.project(centroid) else { continue };
                match surf.lower_near(q, near) {
                    Ok(uv) => (q, uv),
                    Err(_) => continue,
                }
            };
            let off = (q - centroid).norm();
            worst = worst.max(off);
            if !refine || (off <= deviation
                && max_normal_angle([va.norm, vb.norm, vc.norm]) <= angle)
            {
                continue;
            }
            let p2 = (uv.x, uv.y * aspect);
            if !(p2.0.is_finite() && p2.1.is_finite()) || fc.insert(pts.len(), p2).is_err() {
                continue;
            }
            pts.push(p2);
            mesh.verts.push(mesh::Vertex {
                pos: q,
                norm: surf.normal(q, uv),
                color: DVec3::zeros(),
            });
            added += 1;
        }
        triangles = Some(t);
        if added == 0 {
            stats.max_deviation = stats.max_deviation.max(worst);
            break;
        }
    }
    if let Some(t) = triangles {
        for (a, b, c) in t {
            // Vitrine: wind each triangle like the surface normals at its corners; where the 2D
            // mapping is strongly stretched (tori) a thin triangle can come out folded over.
            let [va, vb, vc] = [a, b, c].map(|i| mesh.verts[offset + i]);
            let facing = (vb.pos - va.pos).cross(&(vc.pos - va.pos)).dot(&(va.norm + vb.norm + vc.norm));
            let (b, c) = if facing < 0.0 { (c, b) } else { (b, c) };
            let a = (a + offset) as u32;
            let b = (b + offset) as u32;
            let c = (c + offset) as u32;
            mesh.triangles.push(Triangle { verts:
                if face.same_sense {
                    U32Vec3::new(a, b, c)
                } else {
                    U32Vec3::new(a, c, b)
                }
            });
        }
    }
    // Flip normals of new vertices, depending on the same_sense flag
    if !face.same_sense {
        for v in &mut mesh.verts[v_start..] {
            v.norm = -v.norm;
        }
    }
    Ok(())
}

fn get_surface(s: &StepFile, surf: ap214::Surface) -> Result<Surface, Error> {
    match &s[surf] {
        Entity::CylindricalSurface(c) => {
            let (location, axis, ref_direction) = axis2_placement_3d(s, c.position);
            Ok(Surface::new_cylinder(axis, ref_direction, location, c.radius.0.0.0))
        },
        Entity::ToroidalSurface(c) => {
            let (location, axis, _ref_direction) = axis2_placement_3d(s, c.position);
            Ok(Surface::new_torus(location, axis, c.major_radius.0.0.0, c.minor_radius.0.0.0))
        },
        Entity::Plane(p) => {
            // We'll ignore axis and ref_direction in favor of building an
            // orthonormal basis later on
            let (location, axis, ref_direction) = axis2_placement_3d(s, p.position);
            Ok(Surface::new_plane(axis, ref_direction, location))
        },
        // We treat cones like planes, since that's a valid mapping into 2D
        Entity::ConicalSurface(c) => {
            let (location, axis, ref_direction) = axis2_placement_3d(s, c.position);
            Ok(Surface::new_cone(axis, ref_direction, location, c.semi_angle.0))
        },
        Entity::SphericalSurface(c) => {
            // We'll ignore axis and ref_direction in favor of building an
            // orthonormal basis later on
            let (location, _axis, _ref_direction) = axis2_placement_3d(s, c.position);
            Ok(Surface::new_sphere(location, c.radius.0.0.0))
        },
        Entity::BSplineSurfaceWithKnots(b) =>
        {
            // TODO: make KnotVector::from_multiplicies accept iterators?
            let u_knots: Vec<f64> = b.u_knots.iter().map(|k| k.0).collect();
            let u_multiplicities: Vec<usize> = b.u_multiplicities.iter()
                .map(|&k| k.try_into().expect("Got negative multiplicity"))
                .collect();
            let u_knot_vec = KnotVector::from_multiplicities(
                b.u_degree.try_into().expect("Got negative degree"),
                &u_knots, &u_multiplicities);

            let v_knots: Vec<f64> = b.v_knots.iter().map(|k| k.0).collect();
            let v_multiplicities: Vec<usize> = b.v_multiplicities.iter()
                .map(|&k| k.try_into().expect("Got negative multiplicity"))
                .collect();
            let v_knot_vec = KnotVector::from_multiplicities(
                b.v_degree.try_into().expect("Got negative degree"),
                &v_knots, &v_multiplicities);

            let control_points_list = control_points_2d(s, &b.control_points_list);

            let surf = BSplineSurface::new(
                b.u_closed.0 != Some(true),
                b.v_closed.0 != Some(true),
                u_knot_vec,
                v_knot_vec,
                control_points_list,
            );
            Ok(Surface::BSpline(SampledSurface::new(surf)))
        },
        Entity::ComplexEntity(v) if v.len() == 2 => {
            let bspline = if let Entity::BSplineSurfaceWithKnots(b) = &v[0] {
                b
            } else {
                warn!("Could not get BSplineCurveWithKnots from {:?}", v[0]);
                return Err(Error::UnknownCurveType)
            };
            let rational = if let Entity::RationalBSplineSurface(b) = &v[1] {
                b
            } else {
                warn!("Could not get RationalBSplineCurve from {:?}", v[1]);
                return Err(Error::UnknownCurveType)
            };

            // TODO: make KnotVector::from_multiplicies accept iterators?
            let u_knots: Vec<f64> = bspline.u_knots.iter().map(|k| k.0).collect();
            let u_multiplicities: Vec<usize> = bspline.u_multiplicities.iter()
                .map(|&k| k.try_into().expect("Got negative multiplicity"))
                .collect();
            let u_knot_vec = KnotVector::from_multiplicities(
                bspline.u_degree.try_into().expect("Got negative degree"),
                &u_knots, &u_multiplicities);

            let v_knots: Vec<f64> = bspline.v_knots.iter().map(|k| k.0).collect();
            let v_multiplicities: Vec<usize> = bspline.v_multiplicities.iter()
                .map(|&k| k.try_into().expect("Got negative multiplicity"))
                .collect();
            let v_knot_vec = KnotVector::from_multiplicities(
                bspline.v_degree.try_into().expect("Got negative degree"),
                &v_knots, &v_multiplicities);

            let control_points_list = control_points_2d(
                    s, &bspline.control_points_list)
                .into_iter()
                .zip(rational.weights_data.iter())
                .map(|(ctrl, weight)|
                    ctrl.into_iter()
                        .zip(weight.into_iter())
                        .map(|(p, w)| DVec4::new(p.x * w, p.y * w, p.z * w, *w))
                        .collect())
                .collect();

            let surf = NURBSSurface::new(
                bspline.u_closed.0 != Some(true),
                bspline.v_closed.0 != Some(true),
                u_knot_vec,
                v_knot_vec,
                control_points_list,
            );
            Ok(Surface::NURBS(SampledSurface::new(surf)))

        },
        e => {
            warn!("Could not get surface from {:?}", e);
            Err(Error::UnknownSurfaceType)
        },
    }
}

fn control_points_1d(s: &StepFile, row: &Vec<CartesianPoint>) -> Vec<DVec3> {
    row.iter().map(|p| cartesian_point(s, *p)).collect()
}

fn control_points_2d(s: &StepFile, rows: &Vec<Vec<CartesianPoint>>) -> Vec<Vec<DVec3>> {
    rows.iter()
        .map(|row| control_points_1d(s, row))
        .collect()
}

fn face_bound(s: &StepFile, b: FaceBound) -> Result<Vec<DVec3>, Error> {
    let (bound, orientation) = match &s[b] {
        Entity::FaceBound(b) => (b.bound, b.orientation),
        Entity::FaceOuterBound(b) => (b.bound, b.orientation),
        e => panic!("Could not get bound from {:?} at {:?}", e, b),
    };
    match &s[bound] {
        Entity::EdgeLoop(e) => {
            let mut d = edge_loop(s, &e.edge_list)?;
            if !orientation {
                d.reverse()
            }
            Ok(d)
        },
        Entity::VertexLoop(v) => {
            // This is an "edge loop" with a single vertex, which is
            // used for cones and not really anything else.
            Ok(vec![vertex_point(s, v.loop_vertex)])
        }
        e => panic!("{:?} is not an EdgeLoop", e),
    }
}

fn edge_loop(s: &StepFile, edge_list: &[OrientedEdge])
    -> Result<Vec<DVec3>, Error>
{
    let mut out = Vec::new();
    for (i, e) in edge_list.iter().enumerate() {
        // Remove the last item from the list, since it's the beginning
        // of the following list (hopefully)
        if i > 0 {
            out.pop();
        }
        let edge = s.entity(*e).expect("Could not get OrientedEdge");
        let o = edge_curve(s, edge.edge_element.cast(), edge.orientation)?;
        out.extend(o.into_iter());
    }
    Ok(out)
}

fn edge_curve(s: &StepFile, e: EdgeCurve, orientation: bool) -> Result<Vec<DVec3>, Error> {
    let edge_curve = s.entity(e).expect("Could not get EdgeCurve");
    let curve = curve(s, edge_curve, edge_curve.edge_geometry, orientation)?;

    let (start, end) = if orientation {
        (edge_curve.edge_start, edge_curve.edge_end)
    } else {
        (edge_curve.edge_end, edge_curve.edge_start)
    };
    let u = vertex_point(s, start);
    let v = vertex_point(s, end);
    Ok(curve.build(u, v))
}

fn curve(s: &StepFile, edge_curve: &ap214::EdgeCurve_,
         curve_id: ap214::Curve, orientation: bool) -> Result<Curve, Error>
{
    Ok(match &s[curve_id] {
        Entity::Circle(c) => {
            let (location, axis, ref_direction) = axis2_placement_3d(s, c.position.cast());
            Curve::new_circle(location, axis, ref_direction, c.radius.0.0.0,
                              edge_curve.edge_start == edge_curve.edge_end,
                              edge_curve.same_sense ^ !orientation)
        },
        Entity::Ellipse(c) => {
            let (location, axis, ref_direction) = axis2_placement_3d(s, c.position.cast());
            Curve::new_ellipse(location, axis, ref_direction,
                               c.semi_axis_1.0.0.0, c.semi_axis_2.0.0.0,
                               edge_curve.edge_start == edge_curve.edge_end,
                               edge_curve.same_sense ^ !orientation)
        },
        Entity::BSplineCurveWithKnots(c) => {
            // Vitrine: only refuse what the file says is closed or self-intersecting; many
            // writers leave these flags unknown (.U.).
            if c.closed_curve.0 == Some(true) {
                return Err(Error::ClosedCurve);
            } else if c.self_intersect.0 == Some(true) {
                return Err(Error::SelfIntersectingCurve);
            }

            let control_points_list = control_points_1d(
                s, &c.control_points_list);

            let knots: Vec<f64> = c.knots.iter().map(|k| k.0).collect();
            let multiplicities: Vec<usize> = c.knot_multiplicities.iter()
                .map(|&k| k.try_into().expect("Got negative multiplicity"))
                .collect();
            let knot_vec = KnotVector::from_multiplicities(
                c.degree.try_into().expect("Got negative degree"),
                &knots, &multiplicities);

            let curve = nurbs::BSplineCurve::new(
                c.closed_curve.0 != Some(true),
                knot_vec,
                control_points_list,
            );
            Curve::BSplineCurveWithKnots(SampledCurve::new(curve))
        },
        Entity::ComplexEntity(v) if v.len() == 2 => {
            let bspline = if let Entity::BSplineCurveWithKnots(b) = &v[0] {
                b
            } else {
                warn!("Could not get BSplineCurveWithKnots from {:?}", v[0]);
                return Err(Error::UnknownCurveType)
            };
            let rational = if let Entity::RationalBSplineCurve(b) = &v[1] {
                b
            } else {
                warn!("Could not get RationalBSplineCurve from {:?}", v[1]);
                return Err(Error::UnknownCurveType)
            };
            let knots: Vec<f64> = bspline.knots.iter().map(|k| k.0).collect();
            let multiplicities: Vec<usize> = bspline.knot_multiplicities.iter()
                .map(|&k| k.try_into().expect("Got negative multiplicity"))
                .collect();
            let knot_vec = KnotVector::from_multiplicities(
                bspline.degree.try_into().expect("Got negative degree"),
                &knots, &multiplicities);

            let control_points_list = control_points_1d(
                    s, &bspline.control_points_list)
                .into_iter()
                .zip(rational.weights_data.iter())
                .map(|(p, w)| DVec4::new(p.x * w, p.y * w, p.z * w, *w))
                .collect();

            let curve = nurbs::NURBSCurve::new(
                bspline.closed_curve.0 != Some(true),
                knot_vec,
                control_points_list,
            );
            Curve::NURBSCurve(SampledCurve::new(curve))
        },
        Entity::SurfaceCurve(v) => {
            curve(s, edge_curve, v.curve_3d, orientation)?
        },
        Entity::SeamCurve(v) => {
            curve(s, edge_curve, v.curve_3d, orientation)?
        },
        // The Line type ignores pnt / dir and just uses u and v
        Entity::Line(_) => Curve::new_line(),
        e => {
            warn!("Could not get edge from {:?}", e);
            return Err(Error::UnknownCurveType);
        },
    })
}

fn vertex_point(s: &StepFile, v: Vertex) -> DVec3 {
    cartesian_point(s,
        s.entity(v.cast::<VertexPoint_>())
            .expect("Could not get VertexPoint")
            .vertex_geometry
            .cast())
}
