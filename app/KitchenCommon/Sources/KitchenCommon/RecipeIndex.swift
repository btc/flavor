import SwiftPriorityQueue
import Foundation

public typealias RID = Int32

public struct Recipe: Hashable {
    public let url: URL?
    public let title: String
    public let image: URL?
    public let id: RID
}

public struct RecipeIndex {

    private var index: Flavordb_RecipeIndex {
        Protos.recipes
    }

    // search returns the top K recipes for the given ingredie
    //
    // for info about the algorithm, see:
    // https://nlp.stanford.edu/IR-book/html/htmledition/efficient-scoring-and-ranking-1.html
    //
    public func search(ingredients query: [GID], limit k: Int = 100000) -> [RID] {

        let docScores: [Flavordb_RecipeIndex.Postings.DocumentScore] = query
            .map(getScores) // gets a list of scores for each id in query
            .flatMap { $0 } // flattens the list of lists

        var cumulativeScores: [RID:Float] = [:]

        for p in docScores {
            cumulativeScores[p.document, default: 0] += p.score
        }

        // TODO return docScores.count

        return Self.top(k: k, of: cumulativeScores)
    }

    public func name(ofRecipe rid: RID) -> String? {
        index.recipeTitle[rid]
    }

    public func url(ofRecipe rid: RID) -> String? {
        index.recipeURL[rid]
    }

    public func ingredients(inRecipe rid: RID) -> [GID] {
        index.recipeIngredients[rid]?.gid.map {
            GID($0)
        } ?? []
    }

    public func recipe(_ id: RID) -> Recipe {
        Recipe(
            url: NSURL(string: index.recipeURL[id] ?? "") as URL?,
            title: index.recipeTitle[id] ?? "",
            image: NSURL(string: index.recipeImage[id] ?? "") as URL?,
            id: id
        )
    }

    private func getScores(for g: GID) -> [Flavordb_RecipeIndex.Postings.DocumentScore] {
        index.ingredients[g]?.scores ?? []
    }

    private static func top(k: Int, of candidates: Dictionary<RID, Float>) -> [RID] {

        var pq = PriorityQueue<DocScore>(ascending: true)

        for (candidate, candidate_score) in candidates {

            let queueIsFull = pq.count >= k

            guard queueIsFull, let min = pq.peek() else {
                pq.push(DocScore(id: candidate, score: candidate_score))
                continue
            }

            // NB: there is a subtle optimization here: if scores equal, we prefer to elide the mutations.
            if candidate_score > min.score {
                _ = pq.pop()
                pq.push(DocScore(id: candidate, score: candidate_score))
            }
        }

        return pq.reversed().map { $0.id }
    }
}


fileprivate struct DocScore: Comparable {
    let id: RID
    let score: Float
    static func <(lhs: Self, rhs: Self) -> Bool {
        return lhs.score < rhs.score
    }
}
