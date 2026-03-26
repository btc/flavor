//
//  GroceryListView.swift
//  MVP1 (iOS)
//

import SwiftUI
import KitchenCommon

struct GroceryListView: View {
    @EnvironmentObject private var store: Store
    @Binding var showingHistory: Bool
    @State private var items: [Ingredient] = []
    @State private var searchText = ""
    @State private var searchResults: [Ingredient] = []

    var body: some View {
        List {
            if !showingHistory {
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
            }

            Section {
                ForEach(items, id: \.id) { ingredient in
                    HStack {
                        Image(systemName: Config.grocerySymbol)
                            .foregroundColor(.secondary)
                            .imageScale(.small)
                        Text(ingredient.titleNormalized.lowercased())
                            .foregroundColor(showingHistory ? .secondary : .primary)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .contentShape(Rectangle())
                    .onTapGesture {
                        if showingHistory {
                            undoPurchase(ingredient)
                        } else {
                            markAsPurchased(ingredient)
                        }
                    }
                }
            } header: {
                if !items.isEmpty {
                    Text(showingHistory
                         ? "\(items.count) recently purchased"
                         : "\(items.count) item\(items.count == 1 ? "" : "s")")
                }
            }
        }
        .listStyle(.plain)
        .onAppear {
            reload()
        }
        .onChange(of: showingHistory) { _ in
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

    func reload() {
        if showingHistory {
            items = store.inventory.recentlyChanged(to: .available, within: 30 * 60)
        } else {
            items = store.inventory.items(in: .outOfStock)
        }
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
}

#if DEBUG
struct GroceryListView_Previews: PreviewProvider {
    static var previews: some View {
        NavigationView {
            GroceryListView(showingHistory: .constant(false))
                .environmentObject(try! Store())
        }
    }
}
#endif
