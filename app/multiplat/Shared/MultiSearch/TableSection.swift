//
//  TableSection.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/14/21.
//

// TODO rename identifiers according to comments
enum TableSection: Hashable {
    case az(String) // alphabetical index
    case recipes
    case pairingsSelection // selected ingredients
    case pairings(Int)
    case footer // shown for long lists in many mode
}
