//
//  RecipeList.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 6/2/21.
//

import SwiftUI
import KitchenCommon
import URLImage
import UIKit
import URLImageStore

// TODO remove better Safari dependency. it's unused.

struct RecipeList: View {

    let ingredients: [GID]
    var store: Store?

    @State private var pinned: Set<GID> = []

    @State private var showFilters: Bool = false

    @State private var selectedRecipe: Recipe?
    @State private var pendingRecipeToOpen: RID?

    var recipeSelected: ((RID) -> Void)?
    var selectionToggled: ((GID) -> Void)?
    
    var isSingle: Bool {
        ingredients.count == 1
    }
    
    var recipes: Binding<[RID]> {
        Binding(get: {
            RecipeIndex.search(
                ingredients: Set(ingredients),
                limit: Config.numRecipesInRecipeList,
                pinned: pinned)
        }) { _ in }
    }
    
    var body: some View {

        Group {
            List {
                Section(header: "NYT COOKING") {
                    ForEach(
                        RecipeIndex.search(
                            ingredients: Set(ingredients),
                            limit: Config.numRecipesInRecipeList,
                            pinned: pinned), id: \.self) {

                        recipeID in

                        RecipeView(id: recipeID, ingredients: Set(ingredients))
                            .onTapGesture {
                                selectedRecipe = RecipeIndex.recipe(recipeID)
                            }
                    }
                }
            }
            .navigationTitle("RECIPES")
            .if(!isSingle) { view in
                view.navigationBarItems(
                    trailing: Button(filterButtonText) {
                        showFilters.toggle()
                    }
                )
            }
            .sheet(isPresented: $showFilters) {
                Filters(
                    ingredients: ingredients,
                    pinned: $pinned,
                    recipes: recipes,
                    showFilters: $showFilters)
            }
        }
        .sheet(item: $selectedRecipe, onDismiss: {
            if let rid = pendingRecipeToOpen {
                pendingRecipeToOpen = nil
                recipeSelected?(rid)
            }
        }) { recipe in
            if let store = store {
                RecipePreviewSheet(
                    recipe: recipe,
                    store: store,
                    selection: Set(ingredients),
                    onViewFullRecipe: {
                        pendingRecipeToOpen = recipe.id
                        selectedRecipe = nil
                    },
                    onToggleSelection: { gid in
                        selectionToggled?(gid)
                    }
                )
                .presentationDetents([.fraction(0.75), .large])
                .presentationDragIndicator(.visible)
            }
        }
    }
    
    var filterButtonText: String {
        if pinned.isEmpty {
            return "Filters"
        }
        return "Filters (\(pinned.count))"
    }
    
    func onRecipeSelected(perform action: @escaping (RID) -> Void) -> Self {
        var copy = self
        copy.recipeSelected = action
        return copy
    }

    func onSelectionToggled(perform action: @escaping (GID) -> Void) -> Self {
        var copy = self
        copy.selectionToggled = action
        return copy
    }
}

fileprivate struct Flavor: View {
    
    let g: Ingredient
    
    @Binding var selection: Set<GID>
    
    @State var highlight = false
    
    var body: some View {
        HStack {
            Image(
                selection.contains(g.id) ? .system(.checkmarkCircleFill) : .system(.checkmarkCircle)
            )
            .foregroundColor(.systemBlue)
            Spacer()
            Text(
                g.titleNormalized.uppercased()
            )
        }
        .contentShape(Rectangle())
        .background(highlight ? .systemGray6 : .clear)
        .onTapGesture {
            if selection.contains(g.id) {
                selection.remove(g.id)
            } else {
                selection.insert(g.id)
            }
        }
        .onPress {
            highlight.toggle()
        }
        // TODO highlighting on press
    }
}

fileprivate struct Filters: View {

    private let feedback = UINotificationFeedbackGenerator()
    private let selectionFeedback = UISelectionFeedbackGenerator()
    
    let ingredients: [GID]
    
    @Binding var pinned: Set<GID>
    
    @Binding var recipes: [RID]
    
    @Binding var showFilters: Bool
    
    var body: some View {
        let gs = MatrixStore.ingredients(ingredients)
        
        VStack {
            HStack {
                if !pinned.isEmpty {
                    Button("Clear Filters") {
                        pinned = []
                    }
                }
                Spacer()
                Button(dismissalButtonText) {
                    showFilters = false
                }
            }.padding()
            List(selection: $pinned) {

                Section(header: header, footer: footer) {
                    ForEach(gs, id: \.id) { g in
                        Flavor(g: g, selection: $pinned)
                    }
                }

                if recipes.isEmpty {
                    VStack {

                        Image(.system(.xmarkOctagon))
                            .imageScale(.large)
                            .tintColor(.systemRed)
                            .foregroundColor(.systemRed)
                            .padding(.bottom, 20)
                            .padding(.top, 20)

                        Text("No recipes include all of the selected ingredients.")
                            .padding(.bottom, 20)
                        Text("Deselect an ingredient or tap \"Clear Filters\" to proceed.")
                    }
                }
            }
            .listStyle(InsetGroupedListStyle())
        }
        .onAppear {
            feedback.prepare()
            selectionFeedback.prepare()
        }
        .onChange(of: recipes) { oldValue, newValue in
            if newValue.isEmpty {
                feedback.notificationOccurred(.error)
            } else if !newValue.isEmpty && oldValue.isEmpty {
                feedback.notificationOccurred(.success)
            } else {
                selectionFeedback.selectionChanged()
            }
        }
    }
    
    var dismissalButtonText: String {
        if recipes.count == 1 {
            return "Show 1 Recipe"
        } else {
            return "Show \(recipes.count) Recipes"
        }
    }

    var header: some View {
        Text("Recipes Must Include")
    }

    var footer: some View {
        Text("Select ingredients which must be included in a recipe for that recipe to be shown.")
    }
}

fileprivate struct RecipeView: View {
    
    let id: RID
    let ingredients: Set<GID>
    
    var recipe: Recipe {
        RecipeIndex.recipe(id)
    }
    
    var placeholder: some View {
        Image("RecipePlaceholder")
            .resizable()
            .maxWidth(Config.recipeImageMaxWidth)
            .maxHeight(Config.recipeImageMaxHeight)
            .scaledToFit()
    }
    
    var body: some View {
        HStack {
            URLImage(recipe.image!) {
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
                    .maxWidth(Config.recipeImageMaxWidth)
                    .maxHeight(Config.recipeImageMaxHeight)
                    .scaledToFit()
            }
            
            VStack(alignment: .leading) {
                Text(recipe.title)
                if let s = recipe.intersectionStatement(forSelection: ingredients) {
                    Text(s)
                        .foregroundColor(Config.secondaryTextColor)
                        .font(.footnote)
                }
            }
        }
    }
}

struct RecipeList_Previews: PreviewProvider {
    
    static var previews: some View {
        Filters(
            ingredients: [1, 20, 30],
            pinned: .constant([20]),
            recipes: .constant([5]),
            showFilters: .constant(true)
        )
        RecipeList(ingredients: [1, 20, 30])
    }
}

extension View {
    /// Applies the given transform if the given condition evaluates to `true`.
    /// - Parameters:
    ///   - condition: The condition to evaluate.
    ///   - transform: The transform to apply to the source `View`.
    /// - Returns: Either the original `View` or the modified `View` if the condition is `true`.
    @ViewBuilder func `if`<Content: View>(_ condition: Bool, transform: (Self) -> Content) -> some View {
        if condition {
            transform(self)
        } else {
            self
        }
    }
}
