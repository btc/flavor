//
//  DetailViewController.swift
//  flavordb
//
//  Created by Brian Tiger Chow on 5/10/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import Cocoa
import Combine
import WebKit
import KitchenCommon

class DetailViewController: NSViewController {
    
    let store: Store

    var webview: WKWebView!
    
    var selectionSub: AnyCancellable?
    
    init(store: Store) {
        self.store = store
        
        super.init(nibName: nil, bundle: nil)
    }
    
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }
    
    override func loadView() {
        let webConfiguration = WKWebViewConfiguration()
        webview = WKWebView(frame: .zero, configuration: webConfiguration)
        view = webview
    }
    
    override func viewDidLoad() {
        super.viewDidLoad()
        

        selectionSub = store.$selected
            .receive(on: RunLoop.main)
            .compactMap { $0 }
            .sink {
                // css will be injected to provide helpful formatting
                let css = "<link rel=\"stylesheet\" type=\"text/css\" href=\"stylesheet.css\" />"
                let url = Bundle.main.resourceURL ?? nil // enables the webview to locate the css
                
                self.webview.loadHTMLString(
                    "<html>\(css)\($0.rawHtml)</html>",
                    baseURL: url
                )

        }
    }
    
    override func viewDidLayout() {
        super.viewDidLayout()
    }
}
