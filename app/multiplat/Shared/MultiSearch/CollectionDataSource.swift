//
//  CollectionDataSource.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/31/21.
//

import Foundation
import UIKit

class CollectionDataSource: UICollectionViewDiffableDataSource<TableSection, TableItem> {

    private unowned var coordinator: Coordinator!
    private unowned var collectionView: UICollectionView!

    private var viewModel: SnapshotStrategy {
        coordinator.strategy
    }

    static func manage(collectionView: UICollectionView, coordinator: Coordinator) -> CollectionDataSource {

        let cellRegistration = UICollectionView.CellRegistration<UICollectionViewListCell, TableItem> { cell, indexPath, item in

            var config = cell.defaultContentConfiguration()

            guard let dataSource = collectionView.dataSource as? CollectionDataSource else {
                fatalError()
            }



            switch item {
            case let .ingredient(g):
                config.text = g.titleNormalized.uppercased()
            case let .recipe(r):
                let (intersection, ingredients) = coordinator.selectionIntersection(withRecipe: r.id)
                let desc = intersection.map {
                    $0.titleNormalized
                }.joined(separator: ", ")
                config.text = r.title
                config.secondaryText = "\(intersection.count) of \(ingredients.count) (\(desc))"

                if let image = dataSource.coordinator.images[.recipe(r)] {
                    config.image = image
                    config.imageProperties.maximumSize = CGSize(width: 80, height: 50)
                } else {
                    dataSource.coordinator.fetch(identifier: item) {
                        var currentSnapshot = dataSource.snapshot()
                        guard currentSnapshot.indexOfItem(item) != nil else {
                            return
                        }
                        currentSnapshot.reloadItems([item])
                        dataSource.apply(currentSnapshot, animatingDifferences: true)
                    }
                }
            }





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

}
