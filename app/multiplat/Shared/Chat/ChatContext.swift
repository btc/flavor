// app/multiplat/Shared/Chat/ChatContext.swift

import KitchenCommon
import Combine

enum ChatContext {
    case search(selected: [Ingredient])
    case recipe(Recipe, ingredients: [Ingredient])
    case inventory(available: [Ingredient])
    case general

    var systemPrompt: String {
        let base = "You are fAI, a cooking assistant inside the Flavor app. Be concise and grounded. Plain text only — no markdown, no bullet points, no headers, no bold, no lists. Write in short natural sentences like you're talking to someone in a kitchen. Focus on recipes, ingredient pairings, techniques, and cooking tips."

        switch self {
        case .search(let selected):
            if selected.isEmpty {
                return base + "\n\nThe user is on the search screen but hasn't selected any ingredients yet. Help them explore ingredient ideas."
            }
            let names = selected.map { $0.titleNormalized }.joined(separator: ", ")
            return base + "\n\nThe user has selected these ingredients: \(names). They're exploring what pairs well together. Help with recipe ideas, pairings, and cooking suggestions using these ingredients."

        case .recipe(let recipe, let ingredients):
            let ingredientNames = ingredients.map { $0.titleNormalized }.joined(separator: ", ")
            return base + "\n\nThe user is viewing a recipe: \"\(recipe.title)\". Its ingredients include: \(ingredientNames). Help with questions about this recipe — substitutions, technique tips, variations, or related ideas."

        case .inventory(let available):
            let names = available.map { $0.titleNormalized }.joined(separator: ", ")
            return base + "\n\nThe user is browsing their ingredient inventory. They have: \(names). Help them figure out what to cook with what they have on hand."

        case .general:
            return base + "\n\nThe user is browsing the app. Help with general cooking questions, recipe ideas, or ingredient knowledge."
        }
    }
}

class ChatContextStore: ObservableObject {
    static let shared = ChatContextStore()
    @Published var activeContext: ChatContext = .general
}
