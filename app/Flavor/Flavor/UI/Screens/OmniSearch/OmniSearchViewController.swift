//
//  OmniSearchViewController.swift
//  Flavor
//
//  Created by Brian Tiger Chow on 11/21/21.
//

import Foundation
import UIKit
import SFSafeSymbols

class OmniSearchViewController: UIViewController {

    private lazy var dataSource = makeDataSource()

    private var contentView: UITableView = {
        let v = UITableView(frame: .null, style: .plain) // TODO: correct style?
        return v
    }()

    private lazy var shareButton: UIButton = {
        let image = UIImage(systemSymbol: SFSymbol.squareAndArrowUp)
        let v = UIButton(primaryAction: UIAction(title: "", image: image) {
            [weak self] _ in
            self?.sharePairings.execute()
        })
        return v
    }()

    private lazy var saveButton: UIButton = {
        let image = UIImage(systemSymbol: SFSymbol.bookmark)
        let v = UIButton(primaryAction: UIAction(title: "", image: image) {
            [weak self] _ in
            // TODO save selection
        })
        return v
    }()

    private let sharePairings: SharePairings

    init(sharePairings: SharePairings) {
        self.sharePairings = sharePairings

        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    override func viewDidLoad() {
        super.viewDidLoad()

        setupTableView()
    }

    private func setupTableView() {
        view.addSubview(contentView)
    }

    private func setupNavigation() {

    }
}

private extension OmniSearchViewController {
    func makeDataSource() -> UITableViewDiffableDataSource<Int, Int> {
       // let cellRegistration = makeCell()
      //  let header = makeHeader()

        let dataSource = UITableViewDiffableDataSource<Int, Int>( tableView: contentView) {
            view, indexPath, item in
            if let cell = view.dequeueReusableCell(
                withIdentifier: TableItemCell.reuseIdentifier) as? TableItemCell {
                return cell
            }
            return DI.container.resolve(TableItemCell.self)!
        }

        return dataSource
    }
}

extension OmniSearchViewController: PairingSuggestionsPresenterDelegate {
    func foo() {
        // TODO
    }
}
