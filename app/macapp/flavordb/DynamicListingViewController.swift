//
//  DynamicListingViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/11/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import Combine

// TODO consider using a more robust menu for viewing lists:
// https://github.com/Perspx/PXSourceList

class DynamicListingViewController: IngredientListingViewController, NSMenuDelegate {
    
    let popup = NSPopUpButton()
    let button = NSButton(title: "+", target: nil, action: nil)
    var newListName: String = "" {
        didSet {
            print(newListName)
        }
    }
    
    var namesub: AnyCancellable?
    
    override func viewDidLoad() {
        super.viewDidLoad()
        
        heading.isHidden = true
        
        popup.addItems(withTitles: ["Inventory", "Shopping List (placeholder, not real)"])
        view.addSubview(popup)
        view.addSubview(button)
        
        popup.action = #selector(DynamicListingViewController.popupChanged)
        popup.target = self
        popup.pullsDown = true
        
        button.action = #selector(DynamicListingViewController.buttonActivated)
        button.target = self
        button.isEnabled = false
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
        
        let b = heading.frame
        let buttonWidth = 2 * b.height // so button is a lil chubby / wide
        let (buttonF, popupF) = b.divided(buttonWidth, of: b.width, wrt: .maxXEdge, withPadding: 0)
        
        popup.frame = popupF
        button.frame = buttonF
    }
    
    @objc func popupChanged() {
        // TODO
    }
    
    @objc func buttonActivated() {
        let sheet = NSWindow(contentRect: NSMakeRect(0, 0, 300, 100), styleMask: [], backing: .buffered, defer: false)
        let text = NSTextField()
        
        namesub = NotificationCenter.default
            .publisher(for: NSControl.textDidEndEditingNotification, object: text)
            .map(\.object)
            .compactMap({ $0 as? NSTextField })
            .map(\.stringValue)
            .assign(to: \.newListName, on: self)
        text.action = #selector(DynamicListingViewController.listNameInputChanged)
        text.target = self
        sheet.contentView = text
        text.stringValue = "foo"
        view.window?.beginSheet(sheet, completionHandler: { _ in self.namesub?.cancel() })
    }
    
    @objc func listNameInputChanged() {
        
    }
}
