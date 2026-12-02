# Feature Specification: Open STEP files

**Feature Branch**: `028-step-import`

**Created**: 2026-12-02

**Status**: Draft

**Input**: User description: "Lets implement a STEP file importer. As a Polygon-Modell cannot be easily converted into STEP, no exporter is needed at the moment. Saving STEP to Step should be possible."

## Clarifications

### Session 2026-12-02

- Q: If an opened STEP file is reoriented in Vitrine and then saved as STEP, what is written? → A: The original STEP geometry, unchanged; Vitrine tells the owner the reorientation is not included (FR-012).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Open a STEP file and look at it (Priority: P1)

The owner opens a `.step` or `.stp` file from a CAD program (File › Open, drag and drop, Finder "Open With", or a double-click once Vitrine handles the type) and sees the part or assembly in the 3D view, at its true size, with smooth curved surfaces, ready to orbit, light and inspect like any other model.

**Why this priority**: Viewing CAD output is the core value; nothing else works without it.

**Independent Test**: Open a STEP sample of a single machined part and of a small assembly; both appear correctly sized and shaded.

**Acceptance Scenarios**:

1. **Given** a STEP file of a single solid, **When** the owner opens it, **Then** the solid appears with smooth round faces (no visible facets on a cylinder at normal viewing distance) and the scale bar shows its real size.
2. **Given** a STEP assembly of several parts, **When** the owner opens it, **Then** each part appears in place and is listed in the scene tree under its part name, nested like the assembly.
3. **Given** a STEP file whose parts carry colours, **When** it opens, **Then** the parts show those colours; parts without colour get the default material.
4. **Given** a STEP file in inches, metres or millimetres, **When** it opens, **Then** the model is shown at its real size.

---

### User Story 2 - Save an opened STEP file as STEP again (Priority: P2)

After opening a STEP file, the owner uses Save or Save As and chooses STEP as the format; a valid STEP file is written that other CAD programs open with the full original geometry.

**Why this priority**: Keeps STEP files usable after passing through Vitrine (e.g. Save As under a new name or folder) without turning precise CAD geometry into polygons.

**Independent Test**: Open a STEP file, Save As `.step` under a new name, open the new file in Vitrine and in another CAD program; the geometry is identical.

**Acceptance Scenarios**:

1. **Given** an opened STEP file, **When** the owner chooses Save As, **Then** STEP is offered as a format next to the mesh formats.
2. **Given** an opened STEP file, **When** the owner saves it as STEP, **Then** the written file holds the same exact geometry as the opened one.
3. **Given** an opened STEP file that was reoriented in Vitrine (up-axis changed), **When** the owner saves it as STEP, **Then** the original STEP geometry is written unchanged and Vitrine tells the owner that the reorientation is not part of the STEP file.
4. **Given** a model opened from a mesh format (STL, OBJ, 3MF, glTF), **When** the owner opens Save As, **Then** STEP is not offered.
5. **Given** an opened STEP file, **When** the owner saves it as STL, OBJ, 3MF or glTF, **Then** the triangle mesh shown in Vitrine is written, as for any other model.

### Edge Cases

- A file that is not valid STEP, is damaged or truncated: Vitrine shows an error naming the file and stays usable; nothing half-loaded remains.
- A STEP file with surface types or entities the importer cannot turn into triangles: the parts it can read are shown and the owner is told how many could not be shown; if none can be read, it is an error.
- A STEP file holding no solid geometry (only drawings, points or metadata): error "no 3D geometry found".
- A very large assembly (hundreds of parts, file of 100 MB): opens within the plug-in's time and memory limits or fails with a clear message, never hangs the app.
- The opened file is moved, changed or deleted on disk after opening: saving as STEP still writes the file as it was when opened.
- Files with the `.stp` extension or upper-case `.STEP` open the same way.
- STEP files encoded with non-ASCII part names (STEP's escaped Unicode) show readable names in the tree.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Vitrine MUST open files with the extensions `.step` and `.stp` (any letter case) through every way it opens other models.
- **FR-002**: Solids and surface bodies in the file MUST be turned into triangle meshes fine enough that curved faces look smooth at normal viewing distance.
- **FR-003**: The model MUST be shown at its real size using the length unit stated in the file.
- **FR-004**: The assembly structure MUST appear in the scene tree: one entry per part with its name from the file, nested as in the assembly, each instance at its placed position.
- **FR-005**: Colours assigned to parts or faces in the file MUST be shown; geometry without a colour uses the default material.
- **FR-006**: Invalid or unsupported files MUST produce a clear error message; partly readable files MUST show what could be read and say how much was skipped.
- **FR-007**: There MUST be no conversion of a mesh into STEP: STEP is offered as a save format only for a model that was opened from a STEP file.
- **FR-008**: Saving an opened STEP file as STEP MUST write a file with the original exact geometry (not triangles), readable by other CAD programs.
- **FR-009**: Saving an opened STEP file in a mesh format MUST write the displayed triangles, like any other model.
- **FR-012**: When the model was changed in Vitrine (reoriented) before saving as STEP, the original STEP MUST still be written unchanged and Vitrine MUST tell the owner that the change is not included.
- **FR-010**: Save (⌘S) on an opened STEP file MUST follow the same rules as Save As to STEP.
- **FR-011**: The STEP reader MUST follow the plug-in rules of every other format: sandboxed, no file, network or system access, same time and memory limits.

### Key Entities

- **STEP model**: the opened file — parts (solid or surface bodies with name, colour, faces), assembly instances (part + placement), length unit.
- **Original STEP file**: the exact bytes the owner opened, needed to save STEP again without loss.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Typical single-part STEP files (under 5 MB) appear in under 3 seconds on the owner's Mac.
- **SC-002**: Every STEP sample in `samples/` (at least: a single part with holes and fillets, a coloured assembly of 5+ parts, one inch-based file) opens with correct size, structure and colours.
- **SC-003**: A STEP file saved as STEP from Vitrine opens in another CAD program with geometry identical to the original (same volume and bounding box).
- **SC-004**: A cylinder of 100 mm diameter shows no visible facets in the default view.
- **SC-005**: Damaged or non-STEP files never crash or freeze Vitrine; 100% produce an error message.

## Assumptions

- AP203, AP214 and AP242 files with B-rep solids (the common output of SolidWorks, Fusion, Onshape, FreeCAD, SolidCraft) are the target; PMI annotations, drawings, and STEP-NC are out of scope.
- Faces whose surface type cannot be triangulated are skipped and counted (FR-006) rather than failing the whole file.
- Mesh fineness is fixed by Vitrine (no user setting) for this feature.
- No STEP writer from meshes (owner: a polygon model cannot easily be converted into STEP).
- Opening via Finder/Quick Look for STEP follows the existing document-type mechanism (011/012); adding the STEP type there is in scope, Quick Look previews for STEP are out of scope.
