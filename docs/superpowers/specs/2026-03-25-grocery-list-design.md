# Grocery List Feature — Design Spec

## Overview

Expand the Flavor app from flavor search to also support grocery shopping. The grocery list is a view over existing inventory data — items marked `OUT_OF_STOCK` represent things the user needs to buy. No schema changes required.

## State Model

The existing `list_entries.entry_state` enum maps directly to grocery semantics:

| State | Meaning | Search row icon |
|-------|---------|-----------------|
| `AVAILABLE` | I have this | Bag (existing) |
| `OUT_OF_STOCK` | I need to buy this (grocery list) | Cart (new) |
| `REMOVED` | Don't have, don't want | None |

No new states, no new tables. The `updated_at` timestamp on `list_entries` enables recency queries.

## Data Layer

### New methods on `InventoryStore`

- `items(in state: SQL.Entries.State) -> [Ingredient]` — returns all items matching a given state, alphabetical. Replaces the existing `available()` method as a generalization.
- `recentlyChanged(to state: SQL.Entries.State, within duration: TimeInterval) -> [Ingredient]` — items matching `state` where `updated_at > now - duration`. Requires a DB query (the in-memory cache doesn't track timestamps).
- `batchUpdate(from: SQL.Entries.State, to: SQL.Entries.State)` — flip all items matching `from` to `to`. Updates both DB and in-memory cache.

### Bug fix

`InventoryStore.remove(ingredient:justOutOfStock:)` line 99: when `justOutOfStock == false`, the in-memory cache incorrectly sets `.outOfStock` instead of `.removed`. Fix the cache to reflect the actual state written to DB.

### No new SQL methods expected

`SQL.allEntries(forList:includingRemoved:includingOutOfStock:)` and `SQL.updateEntry(list:ingredient:state:)` should cover the new queries. A new `SQL.batchUpdateEntries(list:from:to:)` method may be needed for the batch operation.

## Views & Navigation

### Grocery List View (new)

- **Location:** My Stuff tab, sibling of Inventory and Pairings.
- **Framework:** SwiftUI, using only system components (List, Section, .searchable, .toolbar). No custom styling. Pivot to UIKit if it doesn't look native alongside existing views.
- **Content:** Alphabetical list of `OUT_OF_STOCK` items.
- **Inline search bar** (`.searchable` modifier) for quick-adding ingredients. Searches the full 824-ingredient set. Tap a search result to set it to `OUT_OF_STOCK`.
- **Tap a list item** → flips to `AVAILABLE` (bought), item leaves the main list.
- **"Recently Purchased" section** — collapsible, shows items changed to `AVAILABLE` within the last 30 minutes (queried via `recentlyChanged(to: .available, within: 30 * 60)`). Tap to undo (flip back to `OUT_OF_STOCK`).
- **"Clear All" action** — low-key placement (toolbar or ellipsis menu). Calls `batchUpdate(from: .outOfStock, to: .removed)`.
- **Tab/section icon:** `cart` SF Symbol.

### Search Result Rows (MultiSearchViewController, existing)

- **Left icon on each row:** bag if `AVAILABLE`, cart if `OUT_OF_STOCK`, nothing if untracked/`REMOVED`.
- **Right-swipe (existing):** add to inventory → sets `AVAILABLE`.
- **Left-swipe (new):** add to grocery list → sets `OUT_OF_STOCK`.

### My Stuff (MyStuffViewController, existing)

- Add navigation to the new Grocery List view, alongside existing Inventory and Pairings navigation.

## Out of Scope

- Multiple grocery lists
- Item quantities
- Manual reordering
- Categories / AI-assisted categorization (future)
- List sharing or export
- Recipe-to-grocery-list integration
