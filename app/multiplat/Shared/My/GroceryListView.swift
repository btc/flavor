//
//  GroceryListView.swift
//  MVP1 (iOS)
//

import SwiftUI
import KitchenCommon

struct GroceryListView: View {
    @EnvironmentObject private var store: Store
    @State private var groceryItems: [Ingredient] = []
    @State private var recentlyPurchased: [Ingredient] = []
    @State private var searchText = ""
    @State private var searchResults: [Ingredient] = []
    @State private var showingRecentlyPurchased = true

    var body: some View {
        List {
            Section {
                HStack {
                    Image(systemName: "magnifyingglass")
                        .foregroundColor(.secondary)
                    TextField("Add ingredient to list", text: $searchText)
                        .autocorrectionDisabled()
                }
            }

            if !searchText.isEmpty && !searchResults.isEmpty {
                Section {
                    ForEach(searchResults, id: \.id) { ingredient in
                        HStack {
                            Image(systemName: Config.grocerySymbolAdd)
                                .foregroundColor(.secondary)
                                .imageScale(.small)
                            Text(ingredient.titleNormalized.lowercased())
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .contentShape(Rectangle())
                        .onTapGesture {
                            addToGroceryList(ingredient)
                            searchText = ""
                        }
                    }
                } header: {
                    Text("Search Results")
                }
            }

            if !recentlyPurchased.isEmpty {
                Section(
                    isExpanded: $showingRecentlyPurchased,
                    content: {
                        ForEach(recentlyPurchased, id: \.id) { ingredient in
                            HStack {
                                Image(systemName: Config.grocerySymbol)
                                    .foregroundColor(.secondary)
                                    .imageScale(.small)
                                Text(ingredient.titleNormalized.lowercased())
                                    .foregroundColor(.secondary)
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .contentShape(Rectangle())
                            .onTapGesture {
                                undoPurchase(ingredient)
                            }
                        }
                    },
                    header: {
                        Text("Recently Purchased")
                    }
                )
            }

            Section {
                ForEach(groceryItems, id: \.id) { ingredient in
                    HStack {
                        Image(systemName: Config.grocerySymbol)
                            .foregroundColor(.secondary)
                            .imageScale(.small)
                        Text(ingredient.titleNormalized.lowercased())
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .contentShape(Rectangle())
                    .onTapGesture {
                        markAsPurchased(ingredient)
                    }
                }
            } header: {
                if !groceryItems.isEmpty {
                    Text("\(groceryItems.count) item\(groceryItems.count == 1 ? "" : "s")")
                }
            }
        }
        .listStyle(.plain)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Menu {
                    Section {
                        SwiftUI.Button(role: .destructive) {
                            clearAll()
                        } label: {
                            Label("Clear All", systemImage: "trash")
                        }
                        .disabled(groceryItems.isEmpty)
                    }
                } label: {
                    Image(systemName: "ellipsis.circle")
                }
            }
        }
        .onAppear {
            reload()
        }
        .onChange(of: searchText) { newValue in
            if newValue.isEmpty {
                searchResults = []
            } else {
                searchResults = store.search(newValue)
            }
        }
    }

    private func reload() {
        groceryItems = store.inventory.items(in: .outOfStock)
        recentlyPurchased = store.inventory.recentlyChanged(
            to: .available,
            within: 30 * 60
        )
    }

    private func markAsPurchased(_ ingredient: Ingredient) {
        _ = store.inventory.add(ingredient: ingredient.id)
        reload()
    }

    private func undoPurchase(_ ingredient: Ingredient) {
        _ = store.inventory.remove(ingredient: ingredient.id, justOutOfStock: true)
        reload()
    }

    private func addToGroceryList(_ ingredient: Ingredient) {
        _ = store.inventory.remove(ingredient: ingredient.id, justOutOfStock: true)
        reload()
    }

    private func clearAll() {
        _ = store.inventory.batchUpdate(from: .outOfStock, to: .removed)
        reload()
    }
}

#if DEBUG
struct GroceryListView_Previews: PreviewProvider {
    static var previews: some View {
        NavigationView {
            GroceryListView()
                .environmentObject(try! Store())
        }
    }
}
#endif
