# Clique View Modes — Design Spec

## Problem

The current Cliques view shows all maximal cliques in a flat list ordered by size. Many cliques share a common core and differ by only one ingredient, creating noise that obscures the interesting combinations.

## Solution

Replace the single flat view with four switchable view modes, each offering a different lens on the same clique data. Add optional recipe subtitles (top matching recipe per clique) that can be toggled independently of view mode.

## View Modes

### 1. Flat (current behavior, upgraded)

The existing view: all cliques listed, grouped into sections by size (largest first), alphabetical within same size. Upgrade: support recipe subtitles.

### 2. Grouped

Cliques sharing a common core (differing by exactly one ingredient) are collapsed into families. The shared core becomes the section header (e.g., "Basil, Garlic, Tomato + 1"). Each row shows only the diff ingredient prefixed with "+" (e.g., "+ Lemon"). Cliques that don't belong to any family appear in an "Ungrouped" section at the bottom.

**Grouping algorithm**: Two cliques are in the same family if they have the same size and share all but one element. Within a family, the core is the intersection of all member cliques. Families are sorted by clique size descending, then by core display string alphabetically. Within a family, variant rows are sorted alphabetically by the diff ingredient name.

**Section header for long ingredient lists**: Use the core ingredient names comma-joined. If this looks too long after implementation, revisit with a truncated or wrapped style.

### 3. Unique (TF-IDF weighted)

All cliques in a single list, scored by ingredient uniqueness. Each ingredient gets an inverse-frequency weight: `log(total_cliques / cliques_containing_ingredient)`. A clique's uniqueness score is the average of its ingredients' weights, normalized to 0.0–1.0.

Cliques are sorted by uniqueness score descending. Sections split into "Most Unique" (score >= 0.5) and "Common" (score < 0.5). Each row shows a colored score pill: green (`#34c759` on `#2a4a2a`) for high uniqueness, amber (`#ff9f0a` on `#4a3a1a`) for low. The pill sits inline after the ingredient names.

### 4. Diverse (greedy non-overlapping)

A curated, short list of non-overlapping cliques that collectively cover as much of the inventory as possible. Algorithm:

1. Sort all cliques by size descending
2. Pick the largest clique, add to results, mark its ingredients as "covered"
3. From remaining cliques, pick the one with the most uncovered ingredients (break ties by total size)
4. Repeat until no clique adds any uncovered ingredient, or a cap of 10 results is reached

Single section header: "Tonight's Ideas". No size grouping — just the curated list.

## Recipe Subtitles

Each clique can optionally show the top 1 or 2 matching recipes as secondary text (`.secondaryLabel`, 12pt) below the ingredient line.

**Recipe matching**: Use the existing `RecipeIndex` in `Protos.recipes`. For a clique's GIDs, find recipes whose ingredient lists have the highest overlap (TF-IDF score sum across clique ingredients). Return the top N recipe titles.

**Display**:
- 0 recipes: no subtitle
- 1 recipe: single subtitle line
- 2 recipes: two subtitle lines stacked

If no recipes match a clique, no subtitle is shown (graceful degradation).

## Menu Toggle

A `UIBarButtonItem` with `SF Symbol: line.3.horizontal.decrease.circle` in the navigation bar's trailing position. Tapping opens a `UIMenu` with two sections:

**Section 1 — View Mode** (radio group, one active at a time):
- Flat (default)
- Grouped
- Unique
- Diverse

Checkmark on the active mode. Selecting a mode reloads the table with the new data/layout.

**Section 2 — Recipes** (radio group, one active at a time):
- No Recipes
- 1 Recipe (default)
- 2 Recipes

Checkmark on the active setting. Changing reloads the table.

Implementation: `UIMenu` with two `.displayInline` child menus for visual separation. Each item is a `UIAction` with `.state = .on` for the active selection.

## Architecture

### Data Layer (KitchenCommon)

`MatrixStore` gets new static methods alongside the existing `findInventoryCliques`:

- `findInventoryCliques(_:)` — existing, returns `[[GID]]` sorted by size. Used by Flat mode.
- `groupInventoryCliques(_:)` — takes output of `findInventoryCliques`, returns grouped families: `[(core: [GID], variants: [[GID]])]`. Used by Grouped mode.
- `scoreCliquesByUniqueness(_:)` — takes cliques, returns `[(clique: [GID], score: Float)]` sorted by score descending. Used by Unique mode.
- `diverseCliques(_:)` — takes cliques, returns `[[GID]]` — the greedy non-overlapping subset. Used by Diverse mode.
- `topRecipes(for:count:)` — takes a `[GID]` clique and count, returns `[String]` recipe titles. Used by all modes when recipes are enabled.

### View Layer

`CliquesViewController` is refactored to support multiple modes. It holds:

- `allCliques: [[GID]]` — the full set from `findInventoryCliques`
- `currentMode: ViewMode` — enum: `.flat`, `.grouped`, `.unique`, `.diverse`
- `recipeCount: Int` — 0, 1, or 2

When mode or recipe count changes, the view recomputes sections and reloads the table. Each mode produces its own section/row model from `allCliques`.

### Cell Design

Standard `UITableViewCell` with `.subtitle` style for 1 recipe, or a custom configuration for 2 recipes (two secondary text lines). The Unique mode's score pill is a small `UILabel` with rounded background added as an accessory or inline in an attributed string.

Context menu (long press) behavior is unchanged: "Search with These" and "Save to My Pairings" on every row in every mode. The clique GIDs for a row in Grouped mode are the core + the variant ingredient.

### Testing (KitchenCommon)

All new `MatrixStore` methods get unit tests in `MatrixStoreTests.swift` using real data from `Protos`:

- **`testGroupInventoryCliques`** — verify that cliques differing by one element are grouped together, core is the intersection, variants contain the diff ingredients, and ungrouped cliques (no family) appear separately.
- **`testGroupInventoryCliquesNoFamilies`** — when no cliques share a core (all fully distinct), every clique is ungrouped.
- **`testScoreCliquesByUniqueness`** — verify scores are in [0, 1], sorted descending. Cliques containing rare ingredients score higher than cliques with ubiquitous ones.
- **`testScoreCliquesByUniquenessEmpty`** — empty input returns empty.
- **`testDiverseCliques`** — verify output cliques are non-overlapping (no shared GIDs), sorted by size, and capped at 10.
- **`testDiverseCliquesCoversInventory`** — verify the greedy algorithm maximizes inventory coverage (the union of selected cliques' GIDs is as large as possible).
- **`testTopRecipes`** — verify returns recipe titles, respects count parameter, returns empty array for cliques with no matching recipes.
- **`testTopRecipesCount`** — requesting 2 recipes returns at most 2, requesting 0 returns empty.

## What This Spec Does NOT Cover

- Custom section header view for Grouped mode (use standard `titleForHeaderInSection` first, revisit if ingredient lists are too long)
- Persisting the user's mode/recipe preference across app launches (can be added later with UserDefaults)
- Animated transitions between modes (simple `reloadData` is fine)
