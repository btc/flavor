//
//  RecipePreviewSheet.swift
//  flavor
//

import SwiftUI
import KitchenCommon
import URLImage

struct RecipePreviewSheet: View {

    let recipe: Recipe
    let store: Store
    let onViewFullRecipe: () -> Void
    let onToggleSelection: ((GID) -> Void)?

    @State private var selection: Set<GID>
    @State private var inventorySnapshot: Set<GID>

    private static let nytOrange = Color(red: 208/255, green: 58/255, blue: 38/255)

    private var ingredients: [Ingredient] {
        RecipeIndex.ingredients(forRecipe: recipe.id)
    }

    private var placeholder: some View {
        Rectangle()
            .fill(Color(.systemGray5))
    }

    init(recipe: Recipe,
         store: Store,
         selection: Set<GID>,
         onViewFullRecipe: @escaping () -> Void,
         onToggleSelection: ((GID) -> Void)? = nil) {
        self.recipe = recipe
        self.store = store
        self.onViewFullRecipe = onViewFullRecipe
        self.onToggleSelection = onToggleSelection
        self._selection = State(initialValue: selection)
        self._inventorySnapshot = State(initialValue: Set(store.inventory.IdsOfAvailable()))
    }

    var body: some View {
        List {
            // Header section: image + title
            Section {
                if let imageURL = recipe.image {
                    URLImage(imageURL) {
                        placeholder
                    }
                    inProgress: { _ in
                        placeholder
                    }
                    failure: { _, _ in
                        placeholder
                    }
                    content: { image in
                        image
                            .resizable()
                            .aspectRatio(contentMode: .fill)
                    }
                    .frame(maxWidth: .infinity, maxHeight: 120)
                    .clipped()
                    .listRowInsets(EdgeInsets())
                }

                VStack(alignment: .leading, spacing: 4) {
                    Text(recipe.title)
                        .font(.title3)
                        .fontWeight(.bold)

                    Text("NYT Cooking")
                        .font(.subheadline)
                        .foregroundColor(.secondary)
                }
            }

            // Ingredients section
            let ingredientList = ingredients
            if !ingredientList.isEmpty {
                Section(header: Text("Ingredients")) {
                    ForEach(ingredientList, id: \.id) { ingredient in
                        let gid = GID(ingredient.id)
                        let isSelected = selection.contains(gid)
                        let inInventory = inventorySnapshot.contains(gid)

                        HStack(spacing: 10) {
                            Image(systemName: Config.inventorySymbol)
                                .font(.callout)
                                .foregroundColor(inInventory ? .secondary : Color(.systemGray5))

                            Text(ingredient.titleNormalized.lowercased())
                                .font(.body)
                                .fontWeight(isSelected ? .semibold : .regular)
                                .foregroundColor(isSelected ? .primary : .secondary)

                            Spacer()

                            if isSelected {
                                Image(systemName: "checkmark")
                                    .font(.callout)
                                    .foregroundColor(.accentColor)
                            }
                        }
                        .contentShape(Rectangle())
                        .onTapGesture {
                            toggleSelection(gid)
                        }
                        .swipeActions(edge: .trailing, allowsFullSwipe: true) {
                            if inInventory {
                                SwiftUI.Button {
                                    toggleInventory(gid)
                                } label: {
                                    Image(systemName: Config.inventorySymbolRemove)
                                }
                                .tint(.red)
                            } else {
                                SwiftUI.Button {
                                    toggleInventory(gid)
                                } label: {
                                    Image(systemName: Config.inventorySymbolAdd)
                                }
                                .tint(.blue)
                            }
                        }
                    }
                }
            }

            // NYT CTA section
            if recipe.url != nil {
                Section {
                    VStack(spacing: 0) {
                        Text("View Full Recipe on NYT Cooking")
                            .fontWeight(.semibold)
                            .foregroundColor(.white)
                            .frame(maxWidth: .infinity)
                            .padding()
                            .background(Self.nytOrange)
                            .cornerRadius(12)
                            .onTapGesture {
                                onViewFullRecipe()
                            }

                        Text("Requires NYT Cooking account & subscription")
                            .font(.caption)
                            .foregroundColor(.secondary)
                            .padding(.top, 8)
                    }
                    .listRowInsets(EdgeInsets(top: 8, leading: 0, bottom: 8, trailing: 0))
                }
            }
        }
        .listStyle(.insetGrouped)
    }

    private func toggleSelection(_ gid: GID) {
        if selection.contains(gid) {
            selection.remove(gid)
        } else {
            selection.insert(gid)
        }
        onToggleSelection?(gid)
    }

    private func toggleInventory(_ gid: GID) {
        if store.inventory.toggle(ingredient: gid) {
            if inventorySnapshot.contains(gid) {
                inventorySnapshot.remove(gid)
            } else {
                inventorySnapshot.insert(gid)
            }
        }
    }
}
