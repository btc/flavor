//
//  Observer.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/15/21.
//

protocol CoordinatorObserver: AnyObject {
    func coordinatorChanged()
}

extension CoordinatorObserver {
    func coordinatorChanged() {
        // default impl
    }
}

class Observation {
    private(set) weak var value: CoordinatorObserver?

    init(_ value: CoordinatorObserver?) {
        self.value = value
    }
}
