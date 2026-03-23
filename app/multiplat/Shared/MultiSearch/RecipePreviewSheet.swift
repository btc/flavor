//
//  RecipePreviewSheet.swift
//  flavor
//

import SwiftUI
import KitchenCommon
import URLImage

struct RecipePreviewSheet: View {

    let recipe: Recipe
    let onViewFullRecipe: () -> Void

    private var ingredients: [Ingredient] {
        RecipeIndex.ingredients(forRecipe: recipe.id)
    }

    private var placeholder: some View {
        Image("RecipePlaceholder")
            .resizable()
            .aspectRatio(contentMode: .fit)
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {

                // Recipe image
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
                            .aspectRatio(contentMode: .fit)
                    }
                    .frame(maxWidth: .infinity)
                    .clipped()
                } else {
                    placeholder
                        .frame(maxWidth: .infinity)
                }

                VStack(alignment: .leading, spacing: 8) {

                    // Title
                    Text(recipe.title)
                        .font(.title2)
                        .fontWeight(.bold)

                    // Source
                    Text("NYT Cooking")
                        .font(.subheadline)
                        .foregroundColor(.secondary)

                }
                .padding(.horizontal)

                // Ingredient chips
                let ingredientList = ingredients
                if !ingredientList.isEmpty {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("Ingredients")
                            .font(.headline)

                        LazyVGrid(
                            columns: [GridItem(.adaptive(minimum: 80))],
                            alignment: .leading,
                            spacing: 8
                        ) {
                            ForEach(ingredientList, id: \.id) { ingredient in
                                Text(ingredient.titleNormalized)
                                    .font(.callout)
                                    .padding(.horizontal, 10)
                                    .padding(.vertical, 6)
                                    .background(Color(.systemGray5))
                                    .cornerRadius(12)
                            }
                        }
                    }
                    .padding(.horizontal)
                }

                // CTA button
                if recipe.url != nil {
                    VStack(spacing: 4) {
                        SwiftUI.Button {
                            onViewFullRecipe()
                        } label: {
                            Text("View Full Recipe on NYT Cooking")
                                .fontWeight(.semibold)
                                .frame(maxWidth: .infinity)
                                .padding()
                                .background(Color(.systemGray4))
                                .cornerRadius(12)
                        }
                        .buttonStyle(.plain)

                        Text("Requires NYT Cooking account")
                            .font(.caption)
                            .foregroundColor(.secondary)
                    }
                    .padding(.horizontal)
                }

                Spacer()
            }
            .padding(.top)
        }
    }
}
