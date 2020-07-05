//
//  IngredientDetailView.swift
//  catalyst
//
//  Created by Brian Tiger Chow on 7/5/20.
//  Copyright © 2020 spanda. All rights reserved.
//

import UIKit
import WebKit
import KitchenCommon

class IngredientDetailView: WKWebView {

    #if targetEnvironment(macCatalyst)
        let textScalingFactor = 2
    #else
        let textScalingFactor = 3
    #endif

    init() {
        super.init(frame: .zero, configuration: WKWebViewConfiguration())
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    func loadIngredientHtml(_ ingredient: Ingredient) {
         // css will be injected to provide helpful formatting
         let cssFile = "<link rel=\"stylesheet\" type=\"text/css\" href=\"stylesheet.css\" />"
         let url = Bundle.main.resourceURL ?? nil // enables the webview to locate the cssFile
         let inlineCSS = "<style>body { font-size: \(textScalingFactor * 100)%; }</style>"
         loadHTMLString(
             "<html>\(cssFile)\(inlineCSS)\(ingredient.rawHtml)</html>",
             baseURL: url
         )
     }
}
