# Recipe Preview — UIKit Rewrite

## Problem

The recipe preview sheet is SwiftUI (`RecipePreviewSheet.swift`) while the rest of the app's core interaction surfaces are UIKit. The ingredient rows lack the swipe-to-inventory and swipe-to-grocery gestures that users rely on in the search page. The SwiftUI sheet also has visual inconsistencies with the UIKit table views elsewhere in the app.

## Solution

Replace `RecipePreviewSheet` with a UIKit `RecipePreviewViewController`. Ingredient rows use the same `SwipyCell`-based swipe behavior and long-press context menus as the search page's `TableItemCell`. The header is compact (thumbnail + title inline) to maximize visible ingredient rows at the 75% sheet detent.

## Scope

- New `RecipePreviewViewController` (UIKit) replacing `RecipePreviewSheet` (SwiftUI)
- New `RecipePreviewCell` (SwipyCell subclass) with identical swipe + context menu behavior to search page
- Compact header: 72pt rounded thumbnail, title, "NYT Cooking" subtitle, ingredient count
- Pinned CTA footer: "View Full Recipe on NYT Cooking" button + subscription disclaimer
- Live selection: toggling ingredients on the preview mutates the Coordinator's selection

### Explicitly out of scope

- Refactoring `TableItemCell` or extracting a shared swipe cell base class (revisit if a third swipe surface appears)
- Changes to the recipe list (`RecipeList.swift`) beyond removing the sheet presentation
- Changes to the recipe data layer (`RecipeIndex.swift`)

## Architecture

### New file: `RecipePreviewViewController.swift`

UIKit view controller presented via `UISheetPresentationController`. Located in `app/multiplat/Shared/MultiSearch/`.

**Inputs:**
- `Recipe` — title, image URL, recipe URL, ID
- `Store` — for inventory reads/writes
- `selection: Set<GID>` — initial snapshot of Coordinator's selection (kept in sync via `onToggleSelection` callback)
- `onViewFullRecipe: () -> Void` — called after sheet dismissal to open Safari
- `onToggleSelection: (GID) -> Void` — propagates selection changes back to Coordinator

**Layout (top to bottom):**

1. **Compact header view** (not in the table — a fixed UIView above it)
   - 72pt x 72pt rounded (10pt radius) recipe thumbnail, async-loaded with placeholder
   - Recipe title (bold, 18pt)
   - "NYT Cooking" subtitle (secondary, 13pt)
   - Ingredient count label (secondary, 12pt, e.g. "12 ingredients")

2. **Ingredients UITableView** (`.plain` style, scrollable, fills remaining space between header and footer)
   - Each row is a `RecipePreviewCell` (SwipyCell subclass)
   - Cell content: inventory status icon (left), ingredient name (lowercase via `Config.Multi.rowTextTransform`)
   - Selected rows get `Config.Multi.selectionRowColor` background highlight
   - Swipe left (0.25 trigger) → toggle inventory (blue indicator, bag icon)
   - Swipe right (0.25 trigger) → toggle grocery list (orange indicator, cart icon)
   - Long-press context menu: Add/Remove Inventory, Add/Remove Grocery List, Add/Remove Selection
   - Tap → toggle selection

3. **Pinned CTA footer** (fixed UIView below the table, always visible)
   - Full-width button: "View Full Recipe on NYT Cooking" (white text, NYT orange background `rgb(208, 58, 38)`, 12pt corner radius)
   - Below button: "Requires NYT Cooking account & subscription" (caption, secondary color)
   - Hidden entirely if `recipe.url` is nil
   - Button tap: dismisses the sheet, then fires `onViewFullRecipe` in the `dismiss(animated:completion:)` completion block

**Chat context:**
- In `viewDidAppear`, set `ChatContextStore.shared.activeContext = .recipe(recipe, ingredients: ingredients)` (preserves existing behavior from `RecipePreviewSheet.onAppear`)

**Presentation:**
- `UISheetPresentationController` with custom 75% detent and `.large()` detent
- `prefersGrabberVisible = true`
- `prefersScrollingExpandsWhenScrolledToEdge = true`

### New file: `RecipePreviewCell.swift`

SwipyCell subclass for ingredient rows. Located in `app/multiplat/Shared/MultiSearch/`.

Duplicates the swipe configuration from `TableItemCell`:
- `shouldAnimateSwipeViews = true`
- `setTriggerPoints(points: [0.25])`
- Left swipe trigger: inventory indicator (bag icon, system blue)
- Right swipe trigger: grocery indicator (cart icon, system orange)

Uses `UIListContentConfiguration` for cell content, same as `TableItemCell.update(configuration:for:)` for ingredients:
- `config.text` = ingredient name via `Config.Multi.rowTextTransform`
- `config.image` = inventory status icon (bag or cart, tinted gray2 or gray6)
- `config.imageProperties.reservedLayoutSize` = `CGSize(width: 5, height: 0)`

**Differences from `TableItemCell`:**
- No `Coordinator` dependency — takes a lightweight delegate/closure protocol instead
- Only handles ingredients (no `.recipe` case)
- Selection highlight via `selectedBackgroundView` (same color as search page)

### Modified: `MultiSearchViewController.swift`

Update `recipeSelected(r:)` (currently at line 250) to present the new `RecipePreviewViewController` instead of wrapping `RecipePreviewSheet` in a `UIHostingController`.

```swift
func recipeSelected(r: Recipe) {
    let vc = RecipePreviewViewController(
        recipe: r,
        store: coordinator.store,
        selection: Set(coordinator.selection.gids),
        onViewFullRecipe: { [weak self] in
            guard let self = self, let url = r.url else { return }
            let config = SFSafariViewController.Configuration()
            config.barCollapsingEnabled = true
            let vc = SFSafariViewController(url: url, configuration: config)
            self.present(vc, animated: true)
        },
        onToggleSelection: { [weak self] gid in
            self?.coordinator.toggleSelection(gid)
        }
    )
    if let sheet = vc.sheetPresentationController {
        let threeQuarter = UISheetPresentationController.Detent.custom { context in
            context.maximumDetentValue * 0.75
        }
        sheet.detents = [threeQuarter, .large()]
        sheet.prefersGrabberVisible = true
        sheet.prefersScrollingExpandsWhenScrolledToEdge = true
    }
    present(vc, animated: true) {
        if let indexPath = self.coordinator.dataSource?.indexPath(for: .recipe(r)) {
            self.contentView.deselectRow(at: indexPath, animated: true)
        }
    }
}
```

### Modified: `RecipeList.swift`

Remove the `.sheet(item: $selectedRecipe)` presentation and the `pendingRecipeToOpen` workaround. Recipe taps now call `recipeSelected?(recipe.id)` directly (the callback flows up to `MultiSearchViewController` which presents the UIKit preview VC). This simplifies `RecipeList` back to a pure list — no sheet management.

Remove: `@State private var selectedRecipe: Recipe?`, `@State private var pendingRecipeToOpen: RID?`, the `.sheet(item:onDismiss:)` modifier, and the `RecipePreviewSheet` import.

### Deleted: `RecipePreviewSheet.swift`

Fully replaced by `RecipePreviewViewController`. No other file imports or references it (it was only used from `RecipeList.swift` and `MultiSearchViewController.recipeSelected`).

### Data flow

```
User taps recipe in RecipeList (or in search table)
  → recipeSelected callback fires
  → MultiSearchViewController.recipeSelected(r:)
    → creates RecipePreviewViewController
    → presents via UISheetPresentationController
      → compact header shows recipe info
      → ingredient table shows swipeable rows
      → user swipes/taps/long-presses ingredients
        → inventory/grocery: writes to Store, reloads cell, haptic
        → selection: calls onToggleSelection, updates local set, reloads cell
      → user taps CTA
        → dismiss(animated:true) { open SFSafariViewController }
```

### Safari dismiss ordering

Since both the preview and Safari are presented from `MultiSearchViewController` using UIKit's `present/dismiss`, we use the `dismiss(animated:completion:)` completion block to ensure Safari is presented only after the preview sheet is fully dismissed. No `pendingRecipeToOpen` workaround needed — that was a SwiftUI-specific issue.

## Files changed

| File | Change |
|------|--------|
| `app/multiplat/Shared/MultiSearch/RecipePreviewViewController.swift` | **New** — UIKit VC with compact header, ingredient table, pinned CTA footer |
| `app/multiplat/Shared/MultiSearch/RecipePreviewCell.swift` | **New** — SwipyCell subclass for ingredient rows with swipe + context menu |
| `app/multiplat/Shared/MultiSearch/MultiSearchViewController.swift` | Update `recipeSelected(r:)` to present UIKit VC |
| `app/multiplat/Shared/MultiSearch/RecipeList.swift` | Remove sheet state, sheet modifier, and pendingRecipeToOpen logic |
| `app/multiplat/Shared/MultiSearch/RecipePreviewSheet.swift` | **Delete** |
