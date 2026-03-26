# Delete Pairings — Design Spec

## Summary

Add swipe-to-delete on pairings in PairingsView with a brief undo toast. No confirmation dialog.

## Behavior

1. User swipes left on a pairing row — standard iOS destructive swipe via `.onDelete`
2. Row animates out immediately (removed from local `pairings` array, wrapped in `withAnimation`)
3. A toast appears at bottom: "Pairing deleted" with an "Undo" tap target
4. Toast auto-dismisses after 3 seconds
5. On dismiss (no undo): `SQL.removePairing(id:)` soft-deletes the pairing in the database
6. On undo tap: re-insert the pairing at its original index (wrapped in `withAnimation`), cancel the timer, dismiss the toast. No DB call needed.

The delete is **optimistic and deferred** — the database write only happens after the undo window expires.

## State Changes in PairingsView

New state properties:

- `@State var pendingDeletion: (index: Int, pairing: (PID, [GID]))?` — the removed item during the undo window
- `@State var undoTask: Task<Void, Never>?` — the 3-second timer task, cancelled on undo

Also fix `ForEach` to use `id: \.element.0` (the PID) instead of `\.offset` for stable identity during delete animations.

## Delete Flow

```
deletePairing(at offsets: IndexSet)
  1. Cancel any existing undoTask (commits previous pending deletion immediately)
  2. Remove pairing from local array (withAnimation), store in pendingDeletion
  3. Start new undoTask:
     - sleep 3 seconds
     - call commitDeletion()

commitDeletion()
  1. Call CollectionsStore.removePairing(id:) on background thread
  2. Clear pendingDeletion

undoDelete()
  1. Cancel undoTask
  2. Re-insert pendingDeletion.pairing at pendingDeletion.index (withAnimation)
  3. Clear pendingDeletion
```

## Store Layer

`CollectionsStore` needs a `removePairing(id:)` method that delegates to `sql.removePairing(id:)`, following the same pattern as `savePairing` and `retrievePairings`. The view accesses it via `store.collections.removePairing(id:)`.

**Prerequisite fix:** `SQL.retrievePairings()` currently does not filter out soft-deleted pairings (no `.filter(Sync.removed == false)`). This must be fixed or the deleted pairing will reappear on next load.

**Note:** `store.getAllPairings()` is called in the current view but does not exist as a method. This appears to be pre-existing WIP code on this branch. The implementation should either add this method to Store (delegating to `collections.retrievePairings`) or update the view to call `collections.retrievePairings` directly.

## Toast UI

A private view within PairingsView.swift. Overlaid at the bottom of the list via `.overlay(alignment: .bottom)`.

Visual spec:
- Rounded rectangle, dark background (`.ultraThinMaterial` or solid dark gray)
- Left side: "Pairing deleted" text (white)
- Right side: "Undo" tap target using `Text` + `.onTapGesture` (**not** `Button(action:label:)` — SwiftUIX overrides that initializer and causes crashes)
- Horizontal padding, ~12pt vertical padding
- Bottom padding ~16pt above safe area
- Appears/disappears with `.transition(.move(edge: .bottom).combined(with: .opacity))`
- Visibility state changes wrapped in `withAnimation` to activate the transition

## Edge Cases

- **Rapid successive deletes:** Starting a new delete commits the previous pending deletion immediately before proceeding.
- **View disappears during undo window:** The `undoTask` should commit the deletion in its body so the deferred delete still completes.
- **View reappears during undo window:** `loadPairings()` should commit any pending deletion and clear the undo state before reloading, to avoid showing the "deleted" pairing again.
- **Empty state:** If deleting the last pairing, the empty state view should appear after the row animates out.
- **commitDeletion failure:** If the DB write fails, log the error. The pairing will reappear on next load — acceptable for this scope.

## Files Changed

- `app/KitchenCommon/Sources/KitchenCommon/CollectionsStore.swift` — add `removePairing(id:)` method
- `app/KitchenCommon/Sources/KitchenCommon/SQL.swift` — add `.filter(Sync.removed == false)` to `retrievePairings()`
- `app/multiplat/Shared/My/PairingsView.swift` — add delete + undo logic, toast UI, fix ForEach identity

## Not In Scope

- Batch/multi-select deletion
- Undo for anything other than the most recent delete
- Changes to the database schema (soft-delete already supported)
