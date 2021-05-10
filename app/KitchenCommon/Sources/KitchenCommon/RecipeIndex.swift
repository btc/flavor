import SwiftPriorityQueue

typealias RID = Int64

struct RecipeIndex {

    var index: Flavordb_RecipeIndex {
        Protos.recipes
    }

    // search returns the top K recipes for the given ingredie
    //
    // for info about the algorithm, see:
    // https://nlp.stanford.edu/IR-book/html/htmledition/efficient-scoring-and-ranking-1.html
    // 
    func search(ingredients query: [GID], limit k: Int = 100000) -> [RID] {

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

    private func getScores(for g: GID) -> [Flavordb_RecipeIndex.Postings.DocumentScore] {
        index.ingredients[g]?.scores ?? []
    }

    private static func top(k: Int, of candidates: Dictionary<RID, Float>) -> [RID] {

        var pq = PriorityQueue<DocScore>(ascending: true)

        for (rid, score) in candidates {

            let queueIsFull = pq.count >= k

            guard queueIsFull, let min = pq.peek() else {
                pq.push(DocScore(id: rid, score: score))
                continue
            }
            if score < min.score {
                continue // skip this
            }
            _ = pq.pop()
            pq.push(DocScore(id: rid, score: score))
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
