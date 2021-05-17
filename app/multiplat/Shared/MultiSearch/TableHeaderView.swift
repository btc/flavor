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
    
    static let reuse: String = String(describing: self)
    
    var section: TableSection? {
        didSet {
            update()
        }
    }
    
    lazy var clear: UIButton = {
        let v = UIButton(type: .system)
        v.setTitle("Clear", for: .normal)
//        let v = UIButton()
//        v.setImage(UIImage(systemName: "trash"), for: .normal)
        v.showsMenuAsPrimaryAction = true
        v.menu = UIMenu(options: .displayInline, children: [
            UIAction(title: "Confirm",
                     image: UIImage(systemName: "trash"),
                     attributes: .destructive) {
                (_) in
            },
        ])
        return v
    }()
    
    override init(reuseIdentifier: String?) {
        super.init(reuseIdentifier: Self.reuse)
        
        clear.translatesAutoresizingMaskIntoConstraints = false
        
        contentView.addSubview(clear)
        
        clear.sizeToFit()
        clear.snp.makeConstraints { (make) -> Void in
            make.height.equalTo(contentView)
            make.width.equalTo(clear.intrinsicContentSize.width)
            make.right.equalTo(contentView.readableContentGuide)
            make.centerY.equalTo(contentView)
        }
        
        update()
    }
    
    required init?(coder aDecoder: NSCoder) {
        fatalError("unimplemented")
    }
    
    static func registerForReuse(on tableView: UITableView) {
        tableView.register(Self.self, forHeaderFooterViewReuseIdentifier: Self.reuse)
    }
    
    static func dequeue(from tableView: UITableView, forSection s: TableSection) -> UITableViewHeaderFooterView {
        let v = tableView.dequeueReusableHeaderFooterView(
            withIdentifier: TableHeaderView.reuse) ?? Self()
        guard let header = v as? TableHeaderView else {
            fatalError("incorrect view type")
        }
        header.section = s
        return header
    }
    
    override func prepareForReuse() {
        super.prepareForReuse()
        section = nil
    }
    
    func update() {
        clear.isHidden = section != .pairingsSelection
    }
}
