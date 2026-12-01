# Data Model: Save and Save As

## Open document
- **Fields**: scene (neutral model), file path, triangle count.
- **Rules**: the path is set when a model finishes loading and replaced when a save to another path succeeds; a failed save keeps it.
- **States**: none open → open(path) → open(new path) after Save As.
