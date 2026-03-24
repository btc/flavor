//
//  RecipePreviewSheet.swift
//  flavor
//

import SwiftUI
import KitchenCommon
import URLImage

struct RecipePreviewSheet: View {

    let recipe: Recipe
    let selection: Set<GID>
    let onViewFullRecipe: () -> Void

    private static let nytOrange = Color(red: 208/255, green: 58/255, blue: 38/255)

    private var ingredients: [Ingredient] {
        RecipeIndex.ingredients(forRecipe: recipe.id)
    }

    private var placeholder: some View {
        Rectangle()
            .fill(Color(.systemGray5))
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {

                // Recipe image — compact, just for vibe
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
                }

                VStack(alignment: .leading, spacing: 4) {
                    Text(recipe.title)
                        .font(.title3)
                        .fontWeight(.bold)

                    Text("NYT Cooking")
                        .font(.subheadline)
                        .foregroundColor(.secondary)
                }
                .padding(.horizontal)

                // Ingredient list
                let ingredientList = ingredients
                if !ingredientList.isEmpty {
                    VStack(alignment: .leading, spacing: 0) {
                        Text("Ingredients")
                            .font(.headline)
                            .padding(.bottom, 8)

                        ForEach(ingredientList, id: \.id) { ingredient in
                            let isSelected = selection.contains(GID(ingredient.id))
                            HStack {
                                Text(ingredient.titleNormalized)
                                    .font(.body)
                                    .fontWeight(isSelected ? .semibold : .regular)
                                    .foregroundColor(isSelected ? .primary : .secondary)
                                Spacer()
                                if isSelected {
                                    Image(systemName: "checkmark")
                                        .font(.caption)
                                        .foregroundColor(.accentColor)
                                }
                            }
                            .frame(minHeight: 36)
                            if ingredient.id != ingredientList.last?.id {
                                Divider()
                            }
                        }
                    }
                    .padding(.horizontal)
                }

                // NYT CTA
                if recipe.url != nil {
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
                    .padding(.horizontal)
                }

                Spacer()
            }
            .padding(.top)
        }
    }
}
