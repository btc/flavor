//
//  CollectionDataSource.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/31/21.
//

import Foundation
import UIKit

// TODO headers
// TODO selection appearance

class CollectionDataSource: UICollectionViewDiffableDataSource<TableSection, TableItem> {

    private unowned var coordinator: Coordinator!
    private unowned var collectionView: UICollectionView!

    private var viewModel: SnapshotStrategy {
        coordinator.strategy
    }

    static func manage(collectionView: UICollectionView, coordinator: Coordinator) -> CollectionDataSource {

        let cellRegistration = UICollectionView.CellRegistration<UICollectionViewListCell, TableItem> { cell, indexPath, item in

            let config = coordinator.update(contentConfiguration: cell.defaultContentConfiguration(),
                                            forItem: item)

            cell.contentConfiguration = config
            cell.backgroundConfiguration = UIBackgroundConfiguration.clear() // TODO systemgray6?
        }

        let dataSource = CollectionDataSource(collectionView: collectionView) {
            // TODO selected background view color  UIColor.systemGray6
            // TODO get content configuration
            (collectionView: UICollectionView, indexPath: IndexPath, item: TableItem) -> UICollectionViewCell? in
            collectionView.dequeueConfiguredReusableCell(using: cellRegistration, for: indexPath, item: item)
        }

        // TODO header view TableHeaderView.registerForReuse(on: tableView)
        collectionView.prefetchDataSource = dataSource
        collectionView.allowsMultipleSelection = true
        collectionView.delegate = dataSource
        dataSource.collectionView = collectionView
        dataSource.coordinator = coordinator
        return dataSource
    }
}

extension CollectionDataSource: UICollectionViewDataSourcePrefetching {
    func collectionView(_ collectionView: UICollectionView, prefetchItemsAt indexPaths: [IndexPath]) {
        coordinator.prefetchItemsAt(indexPaths: indexPaths)
    }
}

extension CollectionDataSource: UICollectionViewDelegate {
    func collectionView(_ collectionView: UICollectionView, didSelectItemAt indexPath: IndexPath) {
        guard let item = itemIdentifier(for: indexPath) else { return }
        coordinator.didSelect(item: item)
    }

    func collectionView(_ collectionView: UICollectionView, didDeselectItemAt indexPath: IndexPath) {
        guard let item = itemIdentifier(for: indexPath) else { return }
        coordinator.didDeselect(item: item)
    }
}
