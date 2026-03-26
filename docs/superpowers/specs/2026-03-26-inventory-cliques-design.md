# Inventory Cliques — Design Spec

## Problem

The app currently uses BLAS (`cblas_sgemv`) to find ingredients that pair well with a user's *selection*. But there's no way to discover maximal groupings *within* the user's inventory — i.e., sets of ingredients where everything pairs with everything.

## Solution

Given the user's inventory (~100 ingredients), extract the inventory-induced subgraph from the 824×824 adjacency matrix, run Bron-Kerbosch (iterative, with pivoting) to find all maximal cliques, and present them in a new list view ordered by size.

## Algorithm

### Subgraph Extraction

1. Get inventory GIDs as `Set<GID>`
2. For each pair `(a, b)` where both are in the inventory set, check `Protos.matrix[a * count + b] == 1.0`
3. If true, call `graph.addEdge(u: a, v: b)`
4. For 100 inventory items: 4,950 matrix lookups — trivial

### Clique Finding

- Use existing `Graph<GID>.findCliques()` (iterative Bron-Kerbosch with pivoting) from `Graph.swift`
- At ~100 nodes and ~5% density (~250 edges), this runs in well under 1ms
- No bugs in the existing implementation; both recursive and iterative versions are correct

### Sorting

- Sort cliques by size descending (largest first)
- Within same size, sort alphabetically by display string (comma-joined ingredient names)
- Ingredient names within each clique sorted alphabetically

## View: CliquesViewController

A `UITableViewController` pushed onto the nav stack when the user taps "Cliques" in `InventoryViewController`.

### Sections

One section per clique size, largest first. Section header text: "5 Ingredients", "4 Ingredients", etc.

### Rows

Each row is one clique. Cell displays ingredient names joined by comma, sorted alphabetically within the clique. Standard `UITableViewCell` (`.default` style) — no custom cell needed.

Example layout:

```
── 4 Ingredients ──────────────
Basil, Garlic, Lemon, Tomato
Dill, Lemon, Salmon, Sour Cream
── 3 Ingredients ──────────────
Basil, Mozzarella, Tomato
Butter, Dill, Salmon
Garlic, Ginger, Soy Sauce
── 2 Ingredients ──────────────
Cilantro, Lime
...
```

### Interactions

- **Tap** → push `MultiSearchViewController` with the clique's GIDs as the selection (same pattern as `didSelectCollection` in `MyStuffViewController`: call `vc.select(ingredients:)`)
- **Long press** → `UIContextMenuConfiguration` with two actions:
  - "Search with These" — same as tap behavior
  - "Save to My Pairings" — calls `store.collections.savePairing(ids)`, shows toast on success/duplicate

### Navigation

- Back button title: "Inventory"
- Matches existing push patterns in the app

## Integration Points

### InventoryViewController

- The `InventoryAction.cliques` case already exists as a placeholder (currently shows "Coming Soon" toast)
- Replace the toast with: build subgraph from inventory, compute cliques, push `CliquesViewController`

### MatrixStore / Protos

- Read `Protos.matrix` directly (already in memory as flat `[Float]` array)
- Use `Protos.count` for row/column stride
- Use `MatrixStore.ingredient(withGID:)` to resolve display names

### CollectionsStore

- Use existing `store.collections.savePairing(ids)` for the "Save to My Pairings" action
- Same API already used by `MultiSearchViewController.saveSelection()`

### Graph.swift

- Use `Graph<GID>` directly — no modifications needed
- The iterative `findCliques()` method is correct and performant

## Performance

- Subgraph extraction: ~5,000 array lookups → microseconds
- Bron-Kerbosch on 100 nodes, ~250 edges, ~5% density: well under 1ms
- Total: sub-millisecond, suitable for real-time updates
- All computation on-device using existing data structures in memory

## Minimum Clique Size

No cutoff — show all cliques including pairs (size 2). The size-based sectioning makes large cliques prominent while keeping pairs accessible.
