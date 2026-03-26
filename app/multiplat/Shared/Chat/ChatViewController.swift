// app/multiplat/Shared/Chat/ChatViewController.swift

import UIKit
import SwiftUI

class ChatViewController: UIViewController {

    private let context: ChatContext
    private let onDismiss: () -> Void
    private var didCallDismiss = false
    private var hostingController: UIHostingController<ChatView>?

    init(context: ChatContext, onDismiss: @escaping () -> Void) {
        self.context = context
        self.onDismiss = onDismiss
        super.init(nibName: nil, bundle: nil)
        modalPresentationStyle = .pageSheet

        if let sheet = sheetPresentationController {
            let threeQuarter = UISheetPresentationController.Detent.custom { context in
                context.maximumDetentValue * 0.6
            }
            sheet.detents = [threeQuarter, .large()]
            sheet.prefersGrabberVisible = true
            sheet.prefersScrollingExpandsWhenScrolledToEdge = true
        }
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    override func viewDidLoad() {
        super.viewDidLoad()

        let viewModel = ChatViewModel(context: context)
        let chatView = ChatView(viewModel: viewModel, onDismiss: { [weak self] in
            self?.dismiss(animated: true)
        })

        let hc = UIHostingController(rootView: chatView)
        addChild(hc)
        view.addSubview(hc.view)
        hc.view.translatesAutoresizingMaskIntoConstraints = false
        NSLayoutConstraint.activate([
            hc.view.topAnchor.constraint(equalTo: view.topAnchor),
            hc.view.bottomAnchor.constraint(equalTo: view.bottomAnchor),
            hc.view.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            hc.view.trailingAnchor.constraint(equalTo: view.trailingAnchor),
        ])
        hc.didMove(toParent: self)
        self.hostingController = hc
    }

    override func viewDidDisappear(_ animated: Bool) {
        super.viewDidDisappear(animated)
        // Guard against double-invocation (X button dismiss + swipe-down both trigger this)
        if !didCallDismiss {
            didCallDismiss = true
            onDismiss()
        }
    }
}
