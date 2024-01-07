//
//  SelectionHeaderView.swift
//  MVP1 (iOS)
//
//  Created by Brian Tiger Chow on 5/16/21.
//

import SnapKit
import KitchenCommon
import UIKit

class TableHeaderView: UITableViewHeaderFooterView {

    static let reuse: String = String(describing: TableHeaderView.self)

    var section: TableSection? {
        didSet {
            setNeedsUpdateConfiguration()
        }
    }

    weak var coordinator: Coordinator?

    lazy var menu: UIButton = {
        let v = UIButton(type: .system)
        v.setImage(UIImage(systemName: "ellipsis.circle"), for: .normal)
        v.showsMenuAsPrimaryAction = true
        v.menu = UIMenu(options: .displayInline, children: [
            UIAction(title: "Save",
                     image: UIImage(systemName: Config.collectionsSymbol)) {
                (_) in
                self.coordinator?.saveSelection()
            },
            UIAction(title: "Share",
                     image: UIImage(systemName: "square.and.arrow.up")) {
                (_) in
                self.coordinator?.shareSelection()
            },
            UIAction(title: "Add All to Inventory",
                     image: UIImage(systemName: Config.inventorySymbolAdd)) {
                (_) in
                self.coordinator?.addSelectionToInventory()
            },
            UIMenu(options: .displayInline, children: [
                UIAction(title: "Clear Selection",
                         image: UIImage(systemName: "minus.circle"),
                         attributes: .destructive) {
                    (_) in
                    // TODO: prompt for confirmation or place a separator here
                    self.coordinator?.clearSelection()
                },
            ]),
        ])
        return v
    }()

    lazy var seeRecipes: UIButton = {
        return UIButton(type: .system, primaryAction: UIAction(title: "See All") { _ in
            self.coordinator?.showRecipes()
        })
    }()

    override init(reuseIdentifier: String?) {
        super.init(reuseIdentifier: Self.reuse)
        menu.translatesAutoresizingMaskIntoConstraints = false
    }

    required init?(coder aDecoder: NSCoder) {
        fatalError("unimplemented")
    }

    static func registerForReuse(on tableView: UITableView) {
        tableView.register(Self.self, forHeaderFooterViewReuseIdentifier: Self.reuse)
    }

    static func dequeue(from tableView: UITableView, forSection s: TableSection) -> TableHeaderView {
        let v = tableView.dequeueReusableHeaderFooterView(
            withIdentifier: TableHeaderView.reuse) ?? Self()
        guard let header = v as? TableHeaderView else {
            fatalError("incorrect view type")
        }
        header.section = s
        return header
    }

    override func updateConfiguration(using state: UIViewConfigurationState) {

        // this is my first time using this new cell configuration pattern. i don't
        // know whether it is necessary to call the super. in this case, it seems safer
        // to do so.
        super.updateConfiguration(using: state)

        for button in [menu, seeRecipes] {
            if !contentView.subviews.contains(button) {
                contentView.addSubview(button)
                button.snp.makeConstraints { (make) -> Void in
                    make.height.equalTo(contentView)
                    make.width.equalTo(button.intrinsicContentSize.width)
                    make.right.equalTo(contentView.layoutMarginsGuide)
                    make.centerY.equalTo(contentView)
                }
            }
        }

        menu.isHidden = !(section == .pairingsSelection)
        seeRecipes.isHidden = !(section == .recipes)
    }

    override func prepareForReuse() {
        super.prepareForReuse()
        section = nil
    }
}
