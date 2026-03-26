// app/multiplat/Shared/Chat/ChatView.swift

import SwiftUI

struct ChatView: View {

    @ObservedObject var viewModel: ChatViewModel
    let onDismiss: () -> Void

    @FocusState private var isInputFocused: Bool

    var body: some View {
        VStack(spacing: 0) {
            // Nav bar
            HStack {
                Text("fAI")
                    .font(.headline)
                    .fontWeight(.bold)
                Spacer()
                Image(systemName: "xmark.circle.fill")
                    .font(.title2)
                    .foregroundColor(.secondary)
                    .onTapGesture { onDismiss() }
            }
            .padding(.horizontal)
            .padding(.vertical, 12)

            Divider()

            // Messages
            ScrollViewReader { proxy in
                ScrollView {
                    LazyVStack(alignment: .leading, spacing: 12) {
                        ForEach(viewModel.messages) { message in
                            MessageBubble(message: message)
                                .id(message.id)
                        }

                        if viewModel.isStreaming && (viewModel.messages.last?.content.isEmpty ?? true) {
                            TypingIndicator()
                                .id("typing")
                        }
                    }
                    .padding()
                }
                .onChange(of: viewModel.messages.count) { _ in
                    withAnimation {
                        proxy.scrollTo(viewModel.messages.last?.id, anchor: .bottom)
                    }
                }
                .onChange(of: viewModel.messages.last?.content) { _ in
                    proxy.scrollTo(viewModel.messages.last?.id, anchor: .bottom)
                }
            }

            Divider()

            // Input
            HStack(spacing: 8) {
                TextField("Ask about cooking...", text: $viewModel.inputText, axis: .vertical)
                    .textFieldStyle(.plain)
                    .lineLimit(1...5)
                    .focused($isInputFocused)
                    .onSubmit { viewModel.send() }

                let canSend = !viewModel.inputText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
                    && !viewModel.isStreaming
                Image(systemName: "arrow.up.circle.fill")
                    .font(.title2)
                    .foregroundColor(canSend ? .accentColor : .gray)
                    .onTapGesture {
                        if canSend { viewModel.send() }
                    }
            }
            .padding(.horizontal)
            .padding(.vertical, 10)
        }
    }
}

// MARK: - Message Bubble

private struct MessageBubble: View {
    let message: ChatMessage

    var body: some View {
        HStack {
            if message.role == .user { Spacer(minLength: 60) }

            Text(message.content)
                .padding(12)
                .background(backgroundColor)
                .foregroundColor(foregroundColor)
                .cornerRadius(16)
                .font(.body)

            if message.role != .user { Spacer(minLength: 60) }
        }
    }

    private var backgroundColor: Color {
        switch message.role {
        case .user: return .accentColor
        case .assistant: return Color(.systemGray6)
        case .error: return Color(.systemRed).opacity(0.15)
        }
    }

    private var foregroundColor: Color {
        switch message.role {
        case .user: return .white
        case .assistant: return .primary
        case .error: return .red
        }
    }
}

// MARK: - Typing Indicator

private struct TypingIndicator: View {
    @State private var opacity: Double = 0.3

    var body: some View {
        HStack(spacing: 4) {
            ForEach(0..<3) { i in
                Circle()
                    .fill(Color.secondary)
                    .frame(width: 8, height: 8)
                    .opacity(opacity)
                    .animation(
                        .easeInOut(duration: 0.6)
                            .repeatForever(autoreverses: true)
                            .delay(Double(i) * 0.2),
                        value: opacity
                    )
            }
        }
        .padding(12)
        .background(Color(.systemGray6))
        .cornerRadius(16)
        .onAppear { opacity = 1.0 }
    }
}
