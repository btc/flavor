//
//  TableSection.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/14/21.
//

import KitchenCommon

// TODO rename identifiers according to comments
enum TableSection: Hashable {
    case az(String) // alphabetical index
    case recipes
    case pairingsSelection // selected ingredients
    case pairings(MatrixStore.Result.Rank)
    case footer // shown for long lists in many mode


    var indexTitle: String {
        switch self {
        case let .az(s):
            return s.uppercased()
        case .recipes:
            return "R"
        case .pairingsSelection:
            return "$"
        case let .pairings(rank):
            return rank.isPerfect ? "P" : String(rank.matched)
        case .footer:
            return "E"
        }
    }
}
