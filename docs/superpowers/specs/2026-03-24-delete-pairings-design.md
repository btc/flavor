# Delete Pairings — Design Spec

## Summary

Add swipe-to-delete on pairings in PairingsView with a brief undo toast. No confirmation dialog.

## Behavior

1. User swipes left on a pairing row — standard iOS destructive swipe via `.onDelete`
2. Row animates out immediately (removed from local `pairings` array)
3. A toast appears at bottom: "Pairing deleted" with an "Undo" button
4. Toast auto-dismisses after 3 seconds
5. On dismiss (no undo): `SQL.removePairing(id:)` soft-deletes the pairing in the database
6. On undo tap: re-insert the pairing at its original index, cancel the timer, dismiss the toast. No DB call needed.

The delete is **optimistic and deferred** — the database write only happens after the undo window expires.

## State Changes in PairingsView

New state properties:

- `@State var pendingDeletion: (index: Int, pairing: (PID, [GID]))?` — the removed item during the undo window
- `@State var undoTask: Task<Void, Never>?` — the 3-second timer task, cancelled on undo

## Delete Flow

```
deletePairing(at offsets: IndexSet)
  1. Cancel any existing undoTask (commits previous pending deletion immediately)
  2. Remove pairing from local array, store in pendingDeletion
  3. Start new undoTask:
     - sleep 3 seconds
     - call commitDeletion()

commitDeletion()
  1. Call store SQL removePairing(id:) on background thread
  2. Clear pendingDeletion

undoDelete()
  1. Cancel undoTask
  2. Re-insert pendingDeletion.pairing at pendingDeletion.index
  3. Clear pendingDeletion
```

## Store Layer

`Store` needs a `removePairing(id:)` method that delegates to `sql.removePairing(id:)`. Currently missing — must be added. The existing `getAllPairings()` call in the view also appears to need this bridge pattern (separate concern, not part of this spec).

## Toast UI

A private view within PairingsView.swift. Overlaid at the bottom of the list via `.overlay(alignment: .bottom)`.

Visual spec:
- Rounded rectangle, dark background (`.ultraThinMaterial` or solid dark gray)
- Left side: "Pairing deleted" text (white)
- Right side: "Undo" button (accent color)
- Horizontal padding, ~12pt vertical padding
- Bottom padding ~16pt above safe area
- Appears/disappears with `.transition(.move(edge: .bottom).combined(with: .opacity))`

## Edge Cases

- **Rapid successive deletes:** Starting a new delete commits the previous pending deletion immediately before proceeding.
- **View disappears during undo window:** The `undoTask` should commit the deletion in its body so the deferred delete still completes.
- **Empty state:** If deleting the last pairing, the empty state view should appear after the row animates out.

## Files Changed

- `app/KitchenCommon/Sources/KitchenCommon/Store.swift` — add `removePairing(id:)` method
- `app/multiplat/Shared/My/PairingsView.swift` — add delete + undo logic and toast UI

## Not In Scope

- Batch/multi-select deletion
- Undo for anything other than the most recent delete
- Changes to the database schema (soft-delete already supported)
