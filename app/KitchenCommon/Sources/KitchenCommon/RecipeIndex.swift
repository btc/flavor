import SwiftPriorityQueue
import Foundation

public typealias RID = Int32

public struct Recipe: Hashable {
    public let url: URL?
    public let title: String
    public let image: URL?
    public let id: RID

    public func intersectionStatement(forSelection selection: Set<GID>) -> String? {
        let (intersection, _) = RecipeIndex.intersection(
            ofRecipe: self.id,
            andSelection: selection
        )
        let desc = intersection
            .map {
                $0.titleNormalized
            }
            .joined(separator: ", ")

        if selection.count == 1 {
            // pass
        } else if intersection.count == selection.count {
            if selection.count == 2 {
                return "has both"
            }
            return "has all \(intersection.count)"
        } else {
            return "has \(intersection.count) (\(desc))"
        }
        return nil
    }
}

public struct RecipeSearchResult {
    public let recipes: [RID]
    public let pinnable: Set<GID>

    public init(recipes: [RID], pinnable: Set<GID>) {
        self.recipes = recipes
        self.pinnable = pinnable
    }
}

public struct RecipeIndex {

    static private var index: Flavordb_RecipeIndex {
        Protos.recipes
    }

    static public func intersection(ofRecipe r: RID, andSelection s: Set<GID>) -> ([Ingredient], [GID]) {
        let gs = ingredients(inRecipe: r)
        let isect = s.intersection(gs)
        let igs = MatrixStore.ingredients(Array(isect))
        return (igs, gs)
    }

    // search returns the top K recipes for the given ingredie
    //
    // for info about the algorithm, see:
    // https://nlp.stanford.edu/IR-book/html/htmledition/efficient-scoring-and-ranking-1.html
    //
    static public func search(ingredients query: Set<GID>, limit k: Int = 100000, pinned: Set<GID>? = nil) -> RecipeSearchResult {

        let docScores: [Flavordb_RecipeIndex.Postings.DocumentScore] = query
            .map(getScores) // gets a list of scores for each id in query
            .flatMap { $0 } // flattens the list of lists

        var recipeScores: [RID:Float] = [:]

        for p in docScores {
            recipeScores[p.document, default: 0] += p.score
        }

        recipeScores = recipeScores
            .filter { (_, score) in score > 0 }

        if let pinned = pinned, !pinned.isEmpty {

            let memberships = pinned.map {
                getScores(for: $0)
                    .map { $0.document }
            }

            let union = memberships.reduce(into: Set<RID>()) { result, curr in
                result.formUnion(curr)
            }

            let intersection = memberships.reduce(into: union) { result, curr in
                result.formIntersection(curr)
            }

            recipeScores = recipeScores
                .filter { (recipe, _) in intersection.contains(recipe) }
        }

        // TODO return docScores.count

        let recipes = Self.top(k: k, of: recipeScores)

        let pinnable = pinnable(of: query, given: recipeScores)

        return RecipeSearchResult(recipes: recipes, pinnable: pinnable)
    }

    static public func name(ofRecipe rid: RID) -> String? {
        index.recipeTitle[rid]
    }

    static public func url(ofRecipe rid: RID) -> String? {
        index.recipeURL[rid]
    }

    static public func ingredients(inRecipe rid: RID) -> [GID] {
        index.recipeIngredients[rid]?.gid.map {
            GID($0)
        } ?? []
    }

    static public func recipe(_ id: RID) -> Recipe {
        Recipe(
            url: NSURL(string: index.recipeURL[id] ?? "") as URL?,
            title: index.recipeTitle[id] ?? "",
            image: NSURL(string: index.recipeImage[id] ?? "") as URL?,
            id: id
        )
    }

    static fileprivate func hasFullImage(recipe id: RID) -> Bool {
        index.recipeImage[id]?.hasSuffix("jpg") ?? false
    }

    static private func getScores(for g: GID) -> [Flavordb_RecipeIndex.Postings.DocumentScore] {
        index.ingredients[g]?.scores ?? []
    }

    private static func top(k: Int, of candidates: Dictionary<RID, Float>) -> [RID] {

        var pq = PriorityQueue<DocScore>(ascending: true)

        for (id, score) in candidates {

            let candidate = DocScore(id: id, score: score)

            let queueIsFull = pq.count >= k

            guard queueIsFull, let min = pq.peek() else {
                pq.push(candidate)
                continue
            }

            // NB: there is a subtle optimization here: if scores equal, we prefer to elide the mutations.
            if candidate > min {
                _ = pq.pop()
                pq.push(candidate)
            }
        }

        return pq.reversed().map { $0.id }
    }

    private static func pinnable(of query: Set<GID>, given recipeScores: [RID:Float]) -> Set<GID> {

        var ingredientsInRecipes = Set<GID>()

        for (r, _) in recipeScores {
            let gids = ingredients(inRecipe: r)
            for gid in gids {
                ingredientsInRecipes.insert(gid)
            }
        }

        var pinnable = Set<GID>()

        for ingredient in query {
            if ingredientsInRecipes.contains(ingredient) {
                pinnable.insert(ingredient)
            }
        }

        return pinnable
    }
}


fileprivate struct DocScore: Comparable {
    let id: RID
    let score: Float
    static func <(lhs: Self, rhs: Self) -> Bool {
        if lhs.score == rhs.score {
            let l_i = RecipeIndex.hasFullImage(recipe: lhs.id) ? 1 : 0
            let r_i = RecipeIndex.hasFullImage(recipe: rhs.id) ? 1 : 0
            if l_i != r_i {
                return l_i < r_i
            }
            return RecipeIndex.name(ofRecipe: lhs.id)! < RecipeIndex.name(ofRecipe: rhs.id)!
        }
        return lhs.score < rhs.score
    }
}
