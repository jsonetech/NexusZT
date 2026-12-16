# ADR 0004: The Commercial Catalog Is Authoritative Data, Not Sample Content

- Status: Accepted
- Date: 2026-12-16

## Context
The Atelier catalog (150 products and 183 styles) is commercial, authoritative
product data. Treating it as demo or sample content would let stale or invented
entries leak into what customers see and buy.

## Decision
1. The commercial catalog is the **authoritative source of truth**; the repository
   does not hand-maintain a parallel copy.
2. Catalog data is **migrated into validated Rust data** through a versioned
   migration, not loaded as untyped sample fixtures.
3. Migration and load **validate** the data: schema, required fields, referential
   integrity between products and styles, unique identifiers, and expected counts.
   Invalid data fails loudly instead of rendering partially.
4. The source version is recorded with the migrated data so drift between the
   commercial source and the repository is detectable.
5. Tests use small synthetic fixtures; they never assert against the commercial
   data itself.

## Consequences
- A catalog update is a reviewed migration with validation evidence, not a hand
  edit.
- Validation failures block a release rather than silently dropping entries.
- Migration tooling and provenance metadata become part of the maintenance load.
- Commercial data handling must respect its license terms.

## Alternatives
- **Load raw catalog JSON at runtime**: rejected because it skips type-level and
  referential validation.
- **Keep the catalog as sample fixtures**: rejected because it conflates demo data
  with commercial truth.
- **Hand-edit entries in Rust source**: rejected because it drifts from the source
  and loses provenance.
