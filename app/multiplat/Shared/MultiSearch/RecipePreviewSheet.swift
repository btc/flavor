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
    @State private var ingredientList: [Ingredient]

    private static let nytOrange = Color(red: 208/255, green: 58/255, blue: 38/255)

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
        self._ingredientList = State(initialValue: RecipeIndex.ingredients(forRecipe: recipe.id))
    }

    var body: some View {
        List {
            RecipeHeaderView(recipe: recipe)

            if !ingredientList.isEmpty {
                Section(header: Text("Ingredients")) {
                    ForEach(ingredientList, id: \.id) { ingredient in
                        IngredientRow(
                            ingredient: ingredient,
                            isSelected: selection.contains(GID(ingredient.id)),
                            inInventory: inventorySnapshot.contains(GID(ingredient.id)),
                            onTapRow: { toggleSelection(GID(ingredient.id)) },
                            onTapInventory: { toggleInventory(GID(ingredient.id)) }
                        )
                    }
                }
            }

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
        .onAppear {
            let ingredients = RecipeIndex.ingredients(forRecipe: recipe.id)
            ChatContextStore.shared.activeContext = .recipe(recipe, ingredients: ingredients)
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

// MARK: - Subviews

private struct RecipeHeaderView: View {
    let recipe: Recipe

    private var placeholder: some View {
        Rectangle()
            .fill(Color(.systemGray5))
    }

    var body: some View {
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
    }
}

private struct IngredientRow: View {
    let ingredient: Ingredient
    let isSelected: Bool
    let inInventory: Bool
    let onTapRow: () -> Void
    let onTapInventory: () -> Void

    var body: some View {
        HStack(spacing: 10) {
            Image(systemName: inInventory ? Config.inventorySymbol : Config.inventorySymbolAdd)
                .font(.body)
                .foregroundColor(inInventory ? .blue : Color(.systemGray4))
                .frame(width: 28, height: 28)
                .contentShape(Rectangle())
                .onTapGesture {
                    onTapInventory()
                }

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
            onTapRow()
        }
    }
}
