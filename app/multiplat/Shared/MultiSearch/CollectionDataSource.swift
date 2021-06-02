//
//  CollectionDataSource.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/31/21.
//

import Foundation
import UIKit
import SkeletonView

// TODO headers: how to replicate UITableView
// TODO section indexes seem get called before the snapshot is populated. or at least, the ds.snapshot and strategy.snapshot are out of sync.
// TODO shimmer for images: doesn't seem lik eit works out of the box with https://github.com/Juanpe/SkeletonView/issues/396

class CollectionDataSource: UICollectionViewDiffableDataSource<TableSection, TableItem> {

    private unowned var coordinator: Coordinator!
    private unowned var collectionView: UICollectionView!

    private var viewModel: SnapshotStrategy {
        coordinator.strategy
    }

    static func manage(collectionView: UICollectionView, coordinator: Coordinator) -> CollectionDataSource {


//        let headerRegistration = UICollectionView.CellRegistration<UICollectionViewListCell> { (cell, indexPath, section) in
//            var content = cell.defaultContentConfiguration()
//            content.text = "foo"
//            cell.contentConfiguration = content
//
//            cell.accessories = [.outlineDisclosure()]
//        }

        let cellRegistration = UICollectionView.CellRegistration<UICollectionViewListCell, TableItem> { cell, indexPath, item in

            let config = coordinator.update(contentConfiguration: cell.defaultContentConfiguration(),
                                            forItem: item)
            cell.contentConfiguration = config
        }

        let dataSource = CollectionDataSource(collectionView: collectionView) {
            // TODO selected background view color  UIColor.systemGray6
            (collectionView: UICollectionView, indexPath: IndexPath, item: TableItem) -> UICollectionViewCell? in
            collectionView.dequeueConfiguredReusableCell(using: cellRegistration, for: indexPath, item: item)
        }
//
//        dataSource.supplementaryViewProvider = { (view, kind, index) in
//            return view.dequeueConfiguredReusableSupplementary(using: headerRegistration, for: index)
//        }

        collectionView.prefetchDataSource = dataSource
        collectionView.allowsMultipleSelection = true
        collectionView.delegate = dataSource

        dataSource.collectionView = collectionView
        dataSource.coordinator = coordinator
        return dataSource
    }

    override func indexTitles(for collectionView: UICollectionView) -> [String]? {

        return nil // TODO what the hell?

        if coordinator.selectedIngredients.count == 1 {
            return nil
        }
        return snapshot().sectionIdentifiers.map {
            $0.indexTitle
        }
    }

    override func collectionView(_ collectionView: UICollectionView, indexPathForIndexTitle title: String, at index: Int) -> IndexPath {
        let section = snapshot().sectionIdentifiers[index]
        guard let item = snapshot().itemIdentifiers(inSection: section).first else {
            fatalError()
        }
        guard let indexPath = indexPath(for: item) else {
            fatalError()
        }
        return indexPath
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
