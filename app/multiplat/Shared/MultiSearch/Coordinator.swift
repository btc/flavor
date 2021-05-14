//
//  Coordinator.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/13/21.
//

import UIKit
import KitchenCommon

protocol Strategy {
    func noop()
}

extension Strategy {
    func noop() {}
}

class Coordinator {

    let store: Store
    let initial: InitialModel
    let many: ManyModel

    var selection = Set<GID>()

    var strategy: Strategy {
        if selection.isEmpty {
            return initial
        }
        return many
    }

    init(store: Store) {
        self.store = store
        self.initial = InitialModel(store: store)
        self.many = ManyModel()
    }

    func didSelect(ingredient g: Ingredient) {
        selection.insert(g.id)
    }
}
