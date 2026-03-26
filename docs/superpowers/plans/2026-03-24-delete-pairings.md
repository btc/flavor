# Delete Pairings Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add swipe-to-delete with a 3-second undo toast to the My Pairings list.

**Architecture:** Deferred optimistic deletion — the row is removed from the UI immediately, the DB soft-delete is deferred until the undo window expires. A bottom toast provides a brief undo option.

**Tech Stack:** SwiftUI, SQLite (via SQLite.swift), KitchenCommon

**Spec:** `docs/superpowers/specs/2026-03-24-delete-pairings-design.md`

---

### File Map

| File | Action | Responsibility |
|------|--------|---------------|
| `app/KitchenCommon/Sources/KitchenCommon/SQL.swift` | Modify (line 414) | Fix `retrievePairings()` to filter soft-deleted rows |
| `app/KitchenCommon/Sources/KitchenCommon/CollectionsStore.swift` | Modify | Add `removePairing(id:)` method |
| `app/KitchenCommon/Sources/KitchenCommon/Store.swift` | Modify | Add `getAllPairings()` and `removePairing(id:)` convenience methods |
| `app/KitchenCommon/Tests/KitchenCommonTests/SQLTests.swift` | Modify | Add tests for remove + filter behavior |
| `app/multiplat/Shared/My/PairingsView.swift` | Modify | Delete UX, undo toast, ForEach identity fix |

---

### Task 1: Fix `retrievePairings()` to filter soft-deleted rows

**Files:**
- Modify: `app/KitchenCommon/Sources/KitchenCommon/SQL.swift:414`
- Test: `app/KitchenCommon/Tests/KitchenCommonTests/SQLTests.swift`

- [ ] **Step 1: Write the failing test**

Add to `SQLTests.swift`:

```swift
func testRemovePairingExcludesFromRetrieval() throws {
    let (db, close) = try makeTempDB()
    defer { close() }

    let pid1 = try db.savePairing([1, 2, 3])
    _ = try db.savePairing([4, 5, 6])

    XCTAssertEqual(2, try db.retrievePairings().count)

    try db.removePairing(id: pid1)

    let remaining = try db.retrievePairings()
    XCTAssertEqual(1, remaining.count)
    XCTAssertEqual([4, 5, 6], remaining[0].ingredientIDs.sorted())
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd app/KitchenCommon && swift test --filter testRemovePairingExcludesFromRetrieval`
Expected: FAIL — `retrievePairings` returns 2 instead of 1 because it doesn't filter removed rows.

- [ ] **Step 3: Fix `retrievePairings()` to filter soft-deleted rows**

In `SQL.swift` line 414, change:

```swift
// Before:
let pairingIDs = try db.prepare(Pairing.table.select(Pairing.id))

// After:
let pairingIDs = try db.prepare(Pairing.table.select(Pairing.id).filter(Sync.removed == false))
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cd app/KitchenCommon && swift test --filter testRemovePairingExcludesFromRetrieval`
Expected: PASS

- [ ] **Step 5: Run all existing SQL tests to check for regressions**

Run: `cd app/KitchenCommon && swift test --filter SQLTests`
Expected: All tests PASS

- [ ] **Step 6: Commit**

```bash
git add app/KitchenCommon/Sources/KitchenCommon/SQL.swift app/KitchenCommon/Tests/KitchenCommonTests/SQLTests.swift
git commit -m "fix: filter soft-deleted pairings from retrievePairings query"
```

---

### Task 2: Add `removePairing(id:)` to `CollectionsStore` and bridge methods to `Store`

**Files:**
- Modify: `app/KitchenCommon/Sources/KitchenCommon/CollectionsStore.swift`
- Modify: `app/KitchenCommon/Sources/KitchenCommon/Store.swift`

- [ ] **Step 1: Add `removePairing` method to `CollectionsStore`**

Add after the `retrievePairings` method (after line 70 in CollectionsStore.swift):

```swift
public func removePairing(id: PID) throws {
    try sql.removePairing(id: id)
}
```

This is a synchronous throwing wrapper — a deliberate style choice. The existing `savePairing`/`retrievePairings` use completion handlers, but the caller (PairingsView) already uses Swift concurrency (`Task.detached`), so a synchronous throwing API is cleaner here.

- [ ] **Step 2: Add `getAllPairings()` and `removePairing(id:)` to `Store`**

The view calls `store.getAllPairings()` (line 75 of PairingsView.swift) but this method doesn't exist. Add these convenience methods to `Store.swift`, inside the `Store` class body:

```swift
public func getAllPairings() throws -> [(PID, [GID])] {
    try sql.retrievePairings().map { ($0.id, $0.ingredientIDs) }
}

public func removePairing(id: PID) throws {
    try collections.removePairing(id: id)
}
```

`getAllPairings()` converts `[SQL.PairingData]` to the `[(PID, [GID])]` tuple format the view expects. `removePairing(id:)` delegates to `CollectionsStore`.

- [ ] **Step 3: Verify it compiles**

Run: `cd app/KitchenCommon && swift build`
Expected: Build succeeds

- [ ] **Step 4: Commit**

```bash
git add app/KitchenCommon/Sources/KitchenCommon/CollectionsStore.swift app/KitchenCommon/Sources/KitchenCommon/Store.swift
git commit -m "feat: add removePairing and getAllPairings to store layer"
```

---

### Task 3: Add delete + undo to `PairingsView`

**Files:**
- Modify: `app/multiplat/Shared/My/PairingsView.swift`

- [ ] **Step 1: Add state properties and fix ForEach identity**

Add new state properties after `errorMessage`:

```swift
@State private var pendingDeletion: (index: Int, pairing: (PID, [GID]))?
@State private var undoTask: Task<Void, Never>?
```

Change the `ForEach` from:

```swift
ForEach(Array(pairings.enumerated()), id: \.offset) { index, pairing in
```

to:

```swift
ForEach(Array(pairings.enumerated()), id: \.element.0) { index, pairing in
```

This uses the PID as a stable identity instead of the array offset, which is critical for correct delete animations.

- [ ] **Step 2: Add `.onDelete` modifier to `ForEach`**

Add the `.onDelete` modifier to the `ForEach` block, after the closing `}` of the `ForEach` content closure:

```swift
ForEach(Array(pairings.enumerated()), id: \.element.0) { index, pairing in
    PairingRowView(
        pairingID: pairing.0,
        ingredientIDs: pairing.1
    )
}
.onDelete(perform: deletePairing)
```

- [ ] **Step 3: Add the toast overlay**

Add `.overlay` modifier to the `List`, after `.listStyle(PlainListStyle())`:

```swift
.overlay(alignment: .bottom) {
    if pendingDeletion != nil {
        HStack {
            Text("Pairing deleted")
                .foregroundColor(.white)
            Spacer()
            Text("Undo")
                .fontWeight(.semibold)
                .foregroundColor(.accentColor)
                .onTapGesture {
                    undoDelete()
                }
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
        .background(Color(.systemGray6).opacity(0.95))
        .background(.ultraThinMaterial)
        .cornerRadius(12)
        .padding(.horizontal, 16)
        .padding(.bottom, 16)
        .transition(.move(edge: .bottom).combined(with: .opacity))
    }
}
```

Note: Uses `Text` + `.onTapGesture` for the undo target, NOT `Button(action:label:)` which crashes due to SwiftUIX override.

- [ ] **Step 4: Add `.onDisappear` to commit pending deletion when leaving the view**

Add `.onDisappear` modifier to the `Group`, alongside `.task` and `.refreshable`:

```swift
.onDisappear {
    commitPendingDeletionSync()
}
```

This ensures the deferred delete completes even if the user navigates away during the undo window.

- [ ] **Step 5: Add the `deletePairing`, `commitPendingDeletionSync`, `undoDelete` methods**

Add these private methods after `loadPairings()`:

```swift
private func deletePairing(at offsets: IndexSet) {
    guard let index = offsets.first else { return }

    // Commit any previous pending deletion immediately
    commitPendingDeletionSync()

    let pairing = pairings[index]
    withAnimation {
        pairings.remove(at: index)
        pendingDeletion = (index: index, pairing: pairing)
    }

    undoTask = Task {
        try? await Task.sleep(nanoseconds: 3_000_000_000)
        guard !Task.isCancelled else { return }
        commitPendingDeletionSync()
    }
}

/// Commits the pending deletion to the database and clears undo state.
/// Safe to call when there is no pending deletion (no-op).
private func commitPendingDeletionSync() {
    guard let pending = pendingDeletion else { return }
    undoTask?.cancel()
    undoTask = nil
    let pid = pending.pairing.0
    withAnimation {
        pendingDeletion = nil
    }
    Task.detached {
        do {
            try store.removePairing(id: pid)
        } catch {
            print("Failed to delete pairing \(pid):", error)
        }
    }
}

private func undoDelete() {
    undoTask?.cancel()
    undoTask = nil
    guard let pending = pendingDeletion else { return }
    withAnimation {
        let insertIndex = min(pending.index, pairings.count)
        pairings.insert(pending.pairing, at: insertIndex)
        pendingDeletion = nil
    }
}
```

Key design decisions:
- `commitPendingDeletionSync()` is a single method used by all commit paths (timer expiry, rapid delete, reload, view disappear) — avoids duplicated logic.
- State is cleared on the main thread first, DB write fires in a detached task — avoids accessing `@State` from async context.
- Error is logged, not silently swallowed.

- [ ] **Step 6: Handle pending deletion on reload**

At the top of `loadPairings()`, before `isLoading = true`, add:

```swift
// Commit any pending deletion before reloading
commitPendingDeletionSync()
```

- [ ] **Step 7: Verify it compiles**

Build the Xcode project (MVP1 scheme) or run: `cd app/KitchenCommon && swift build`
Expected: Build succeeds

- [ ] **Step 8: Commit**

```bash
git add app/multiplat/Shared/My/PairingsView.swift
git commit -m "feat: add swipe-to-delete with undo toast on pairings"
```

---

### Task 4: Manual smoke test

- [ ] **Step 1: Test swipe-to-delete**

Run the app, go to My Pairings with at least 2 saved pairings. Swipe left on one — verify:
- Row animates out
- Toast appears at bottom with "Pairing deleted" and "Undo"
- After 3 seconds, toast disappears

- [ ] **Step 2: Test undo**

Swipe to delete a pairing. Tap "Undo" within 3 seconds — verify:
- Row reappears at its original position
- Toast disappears

- [ ] **Step 3: Test rapid successive deletes**

Delete one pairing, then immediately delete another before the first toast expires — verify:
- First deletion is committed (doesn't come back on refresh)
- Second deletion has its own undo window

- [ ] **Step 4: Test persistence**

Delete a pairing, let the undo window expire. Pull-to-refresh or navigate away and back — verify:
- Deleted pairing does not reappear

- [ ] **Step 5: Test navigate-away-and-back**

Delete a pairing, navigate away within 3 seconds, then come back — verify:
- Deleted pairing does not reappear (committed on disappear)
- No toast visible on return

- [ ] **Step 6: Test empty state**

If only one pairing exists, delete it — verify:
- Empty state ("No pairings yet") appears after the row animates out
