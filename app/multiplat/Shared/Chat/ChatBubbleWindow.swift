// app/multiplat/Shared/Chat/ChatBubbleWindow.swift

import UIKit

class ChatBubbleWindow: UIWindow {

    private static let bubbleSize: CGFloat = 56
    private static let edgePadding: CGFloat = 8

    private let bubbleButton = UIView()
    private var panStartCenter: CGPoint = .zero

    var onTap: (() -> Void)?

    override init(windowScene: UIWindowScene) {
        super.init(windowScene: windowScene)

        windowLevel = .alert + 1
        backgroundColor = .clear
        isHidden = false

        let vc = PassthroughViewController()
        rootViewController = vc

        setupBubble(in: vc.view)
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        // Only intercept touches that land on the bubble
        let bubblePoint = convert(point, to: bubbleButton)
        guard bubbleButton.point(inside: bubblePoint, with: event) else {
            return nil
        }
        return bubbleButton.hitTest(bubblePoint, with: event)
    }

    // MARK: - Setup

    private func setupBubble(in container: UIView) {
        let size = Self.bubbleSize
        bubbleButton.frame = CGRect(x: 0, y: 0, width: size, height: size)
        bubbleButton.backgroundColor = .systemBlue
        bubbleButton.layer.cornerRadius = size / 2
        bubbleButton.layer.shadowColor = UIColor.black.cgColor
        bubbleButton.layer.shadowOpacity = 0.25
        bubbleButton.layer.shadowOffset = CGSize(width: 0, height: 2)
        bubbleButton.layer.shadowRadius = 4

        let icon = UIImageView(image: UIImage(systemName: "bubble.left.fill"))
        icon.tintColor = .white
        icon.contentMode = .scaleAspectFit
        icon.translatesAutoresizingMaskIntoConstraints = false
        bubbleButton.addSubview(icon)
        NSLayoutConstraint.activate([
            icon.centerXAnchor.constraint(equalTo: bubbleButton.centerXAnchor),
            icon.centerYAnchor.constraint(equalTo: bubbleButton.centerYAnchor),
            icon.widthAnchor.constraint(equalToConstant: 24),
            icon.heightAnchor.constraint(equalToConstant: 24),
        ])

        container.addSubview(bubbleButton)

        // Initial position: bottom-right
        let screenBounds = windowScene?.coordinateSpace.bounds ?? UIScreen.main.bounds
        bubbleButton.center = CGPoint(
            x: screenBounds.maxX - size / 2 - Self.edgePadding,
            y: screenBounds.maxY - size - 100
        )

        let tap = UITapGestureRecognizer(target: self, action: #selector(bubbleTapped))
        bubbleButton.addGestureRecognizer(tap)

        let pan = UIPanGestureRecognizer(target: self, action: #selector(bubbleDragged(_:)))
        bubbleButton.addGestureRecognizer(pan)
    }

    // MARK: - Gestures

    @objc private func bubbleTapped() {
        onTap?()
    }

    @objc private func bubbleDragged(_ gesture: UIPanGestureRecognizer) {
        guard let container = rootViewController?.view else { return }
        let translation = gesture.translation(in: container)

        switch gesture.state {
        case .began:
            panStartCenter = bubbleButton.center
        case .changed:
            bubbleButton.center = CGPoint(
                x: panStartCenter.x + translation.x,
                y: panStartCenter.y + translation.y
            )
        case .ended, .cancelled:
            snapToNearestEdge(in: container)
        default:
            break
        }
    }

    private func snapToNearestEdge(in container: UIView) {
        let bounds = container.bounds.inset(by: container.safeAreaInsets)
        let center = bubbleButton.center
        let halfSize = Self.bubbleSize / 2
        let padding = Self.edgePadding

        let leftX = bounds.minX + halfSize + padding
        let rightX = bounds.maxX - halfSize - padding

        let snappedX = (center.x < bounds.midX) ? leftX : rightX
        let clampedY = min(max(center.y, bounds.minY + halfSize + padding),
                           bounds.maxY - halfSize - padding)

        UIView.animate(withDuration: 0.3, delay: 0,
                       usingSpringWithDamping: 0.7,
                       initialSpringVelocity: 0.5) {
            self.bubbleButton.center = CGPoint(x: snappedX, y: clampedY)
        }
    }

    // MARK: - Show / Hide

    func showBubble() {
        isHidden = false
    }

    func hideBubble() {
        isHidden = true
    }
}

// MARK: - Passthrough ViewController

/// A view controller whose view passes through all touches except those on the bubble.
private class PassthroughViewController: UIViewController {
    override func loadView() {
        view = PassthroughView()
    }
}

private class PassthroughView: UIView {
    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        let hit = super.hitTest(point, with: event)
        // Only intercept touches that land on a subview (the bubble), not the background
        return hit === self ? nil : hit
    }
}
