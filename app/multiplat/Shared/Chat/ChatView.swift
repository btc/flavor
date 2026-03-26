// app/multiplat/Shared/Chat/ChatView.swift

import SwiftUI

struct ChatView: View {

    @ObservedObject var viewModel: ChatViewModel
    let onDismiss: () -> Void

    @FocusState private var isInputFocused: Bool

    private static let bg = Color(white: 0.08)
    private static let userBg = Color(white: 0.20)
    private static let assistantBg = Color(white: 0.15)
    private static let inputBg = Color(white: 0.12)
    private static let textColor = Color(white: 0.92)
    private static let dimText = Color(white: 0.55)

    var body: some View {
        VStack(spacing: 0) {
            // Header
            HStack(spacing: 10) {
                RoundedRectangle(cornerRadius: 8)
                    .fill(Color(white: 0.25))
                    .frame(width: 30, height: 30)
                    .overlay(
                        Text("f")
                            .font(.system(size: 16, weight: .bold, design: .rounded))
                            .foregroundColor(Self.textColor)
                    )

                Text("fAI")
                    .font(.system(size: 17, weight: .semibold))
                    .foregroundColor(Self.textColor)

                Spacer()

                Image(systemName: "xmark")
                    .font(.system(size: 14, weight: .medium))
                    .foregroundColor(Self.dimText)
                    .frame(width: 28, height: 28)
                    .background(Color(white: 0.20))
                    .clipShape(Circle())
                    .onTapGesture { onDismiss() }
            }
            .padding(.horizontal, 16)
            .padding(.vertical, 14)
            .background(Self.bg)

            Rectangle()
                .fill(Color(white: 0.20))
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
                .background(Self.bg)
                .scrollDismissesKeyboard(.interactively)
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
                    .fill(Color(white: 0.20))
                    .frame(height: 0.5)

                HStack(alignment: .bottom, spacing: 10) {
                    TextField("Ask about cooking...", text: $viewModel.inputText, axis: .vertical)
                        .textFieldStyle(.plain)
                        .lineLimit(1...5)
                        .focused($isInputFocused)
                        .font(.body)
                        .foregroundColor(Self.textColor)
                        .onSubmit { viewModel.send() }

                    let canSend = !viewModel.inputText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
                        && !viewModel.isStreaming
                    Image(systemName: "arrow.up.circle.fill")
                        .font(.system(size: 28))
                        .foregroundColor(canSend ? Self.textColor : Color(white: 0.30))
                        .onTapGesture {
                            if canSend { viewModel.send() }
                        }
                }
                .padding(.horizontal, 14)
                .padding(.vertical, 10)
            }
            .background(Self.inputBg)
        }
        .background(Self.bg)
    }
}

// MARK: - Message Bubble

private struct MessageBubble: View {
    let message: ChatMessage

    private static let userBg = Color(white: 0.20)
    private static let assistantBg = Color(white: 0.15)
    private static let textColor = Color(white: 0.92)

    var body: some View {
        HStack {
            if message.role == .user { Spacer(minLength: 48) }

            Text(message.content)
                .font(.body)
                .lineSpacing(3)
                .foregroundColor(foregroundColor)
                .padding(.horizontal, 14)
                .padding(.vertical, 10)
                .background(backgroundColor)
                .clipShape(RoundedRectangle(cornerRadius: 20))

            if message.role != .user { Spacer(minLength: 48) }
        }
    }

    private var backgroundColor: Color {
        switch message.role {
        case .user: return Self.userBg
        case .assistant: return Self.assistantBg
        case .error: return Color(white: 0.15)
        }
    }

    private var foregroundColor: Color {
        switch message.role {
        case .user: return Self.textColor
        case .assistant: return Self.textColor
        case .error: return Color(white: 0.70)
        }
    }
}

// MARK: - Typing Indicator

private struct TypingIndicator: View {
    @State private var opacity: Double = 0.3

    var body: some View {
        HStack(spacing: 5) {
            ForEach(0..<3) { i in
                Circle()
                    .fill(Color(white: 0.50))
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
        .background(Color(white: 0.15))
        .clipShape(RoundedRectangle(cornerRadius: 20))
        .onAppear { opacity = 1.0 }
    }
}
