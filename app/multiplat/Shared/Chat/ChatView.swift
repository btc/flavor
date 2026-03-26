// app/multiplat/Shared/Chat/ChatView.swift

import SwiftUI

struct ChatView: View {

    @ObservedObject var viewModel: ChatViewModel
    let onDismiss: () -> Void

    @FocusState private var isInputFocused: Bool

    private static let warmOrange = Color(red: 208/255, green: 88/255, blue: 48/255)
    private static let warmBg = Color(red: 250/255, green: 247/255, blue: 243/255)
    private static let assistantBg = Color(red: 240/255, green: 236/255, blue: 230/255)
    private static let userBg = Color(red: 208/255, green: 88/255, blue: 48/255).opacity(0.15)

    var body: some View {
        VStack(spacing: 0) {
            // Header
            HStack(spacing: 10) {
                // Branded badge
                RoundedRectangle(cornerRadius: 8)
                    .fill(LinearGradient(
                        colors: [Self.warmOrange, Self.warmOrange.opacity(0.8)],
                        startPoint: .topLeading,
                        endPoint: .bottomTrailing
                    ))
                    .frame(width: 30, height: 30)
                    .overlay(
                        Text("f")
                            .font(.system(size: 16, weight: .bold, design: .rounded))
                            .foregroundColor(.white)
                    )

                Text("fAI")
                    .font(.system(size: 17, weight: .semibold))

                Spacer()

                Image(systemName: "xmark")
                    .font(.system(size: 14, weight: .medium))
                    .foregroundColor(Color(.tertiaryLabel))
                    .frame(width: 28, height: 28)
                    .background(Color(.systemGray5))
                    .clipShape(Circle())
                    .onTapGesture { onDismiss() }
            }
            .padding(.horizontal, 16)
            .padding(.vertical, 14)

            // Subtle divider
            Rectangle()
                .fill(LinearGradient(
                    colors: [.clear, Color(.separator), .clear],
                    startPoint: .leading,
                    endPoint: .trailing
                ))
                .frame(height: 0.5)

            // Messages
            ScrollViewReader { proxy in
                ScrollView {
                    LazyVStack(alignment: .leading, spacing: 10) {
                        ForEach(viewModel.messages) { message in
                            MessageBubble(message: message)
                                .id(message.id)
                        }

                        if viewModel.isStreaming && (viewModel.messages.last?.content.isEmpty ?? true) {
                            TypingIndicator()
                                .id("typing")
                        }
                    }
                    .padding(.horizontal, 14)
                    .padding(.vertical, 12)
                }
                .background(Self.warmBg)
                .onChange(of: viewModel.messages.count) {
                    withAnimation {
                        proxy.scrollTo(viewModel.messages.last?.id, anchor: .bottom)
                    }
                }
                .onChange(of: viewModel.messages.last?.content) {
                    proxy.scrollTo(viewModel.messages.last?.id, anchor: .bottom)
                }
            }

            // Input area
            VStack(spacing: 0) {
                Rectangle()
                    .fill(Color(.separator).opacity(0.3))
                    .frame(height: 0.5)

                HStack(alignment: .bottom, spacing: 10) {
                    TextField("Ask about cooking...", text: $viewModel.inputText, axis: .vertical)
                        .textFieldStyle(.plain)
                        .lineLimit(1...5)
                        .focused($isInputFocused)
                        .font(.body)
                        .onSubmit { viewModel.send() }

                    let canSend = !viewModel.inputText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
                        && !viewModel.isStreaming
                    Image(systemName: "arrow.up.circle.fill")
                        .font(.system(size: 28))
                        .foregroundColor(canSend ? Self.warmOrange : Color(.systemGray4))
                        .onTapGesture {
                            if canSend { viewModel.send() }
                        }
                }
                .padding(.horizontal, 14)
                .padding(.vertical, 10)
            }
            .background(.white)
        }
        .background(.white)
    }
}

// MARK: - Message Bubble

private struct MessageBubble: View {

    private static let warmOrange = Color(red: 208/255, green: 88/255, blue: 48/255)
    private static let assistantBg = Color(red: 240/255, green: 236/255, blue: 230/255)
    private static let userBg = Color(red: 208/255, green: 88/255, blue: 48/255).opacity(0.15)

    let message: ChatMessage

    var body: some View {
        HStack {
            if message.role == .user { Spacer(minLength: 48) }

            Text(message.content)
                .font(.body)
                .lineSpacing(3)
                .padding(.horizontal, 14)
                .padding(.vertical, 10)
                .background(backgroundColor)
                .foregroundColor(foregroundColor)
                .clipShape(RoundedRectangle(cornerRadius: 20))

            if message.role != .user { Spacer(minLength: 48) }
        }
    }

    private var backgroundColor: Color {
        switch message.role {
        case .user: return Self.userBg
        case .assistant: return Self.assistantBg
        case .error: return Color(.systemRed).opacity(0.1)
        }
    }

    private var foregroundColor: Color {
        switch message.role {
        case .user: return Color(red: 80/255, green: 30/255, blue: 10/255)
        case .assistant: return Color(.label)
        case .error: return .red
        }
    }
}

// MARK: - Typing Indicator

private struct TypingIndicator: View {
    @State private var opacity: Double = 0.3

    private static let assistantBg = Color(red: 240/255, green: 236/255, blue: 230/255)

    var body: some View {
        HStack(spacing: 5) {
            ForEach(0..<3) { i in
                Circle()
                    .fill(Color(.tertiaryLabel))
                    .frame(width: 7, height: 7)
                    .opacity(opacity)
                    .animation(
                        .easeInOut(duration: 0.6)
                            .repeatForever(autoreverses: true)
                            .delay(Double(i) * 0.2),
                        value: opacity
                    )
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 12)
        .background(Self.assistantBg)
        .clipShape(RoundedRectangle(cornerRadius: 20))
        .onAppear { opacity = 1.0 }
    }
}
