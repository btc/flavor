// app/multiplat/Shared/Chat/ChatViewModel.swift

import Foundation
import Combine

struct ChatMessage: Identifiable {
    let id: UUID
    let role: Role
    var content: String

    enum Role {
        case user
        case assistant
        case error
    }

    init(role: Role, content: String) {
        self.id = UUID()
        self.role = role
        self.content = content
    }
}

@MainActor
class ChatViewModel: ObservableObject {

    @Published var messages: [ChatMessage] = []
    @Published var isStreaming = false
    @Published var inputText = ""

    private let context: ChatContext
    private var streamTask: Task<Void, Never>?
    private static let openerMessage = ClaudeMessage(role: "user", content: "[open]")

    init(context: ChatContext) {
        self.context = context
        sendOpener()
    }

    private func sendOpener() {
        isStreaming = true
        let assistantIndex = messages.count
        messages.append(ChatMessage(role: .assistant, content: ""))

        streamTask = Task {
            do {
                let stream = ClaudeAPIService.stream(
                    messages: [Self.openerMessage],
                    systemPrompt: context.systemPrompt
                )
                for try await text in stream {
                    messages[assistantIndex].content += text
                }
            } catch {
                let errorMessage = (error as? ClaudeAPIError)?.errorDescription
                    ?? "Something went wrong."
                messages.append(ChatMessage(role: .error, content: errorMessage))
            }
            isStreaming = false
        }
    }

    func send() {
        let text = inputText.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty, !isStreaming else { return }

        inputText = ""
        messages.append(ChatMessage(role: .user, content: text))

        // Prepend the hidden opener exchange so the API has full context
        var apiMessages = [Self.openerMessage]
        apiMessages += messages.compactMap { msg -> ClaudeMessage? in
            switch msg.role {
            case .user: return ClaudeMessage(role: "user", content: msg.content)
            case .assistant: return ClaudeMessage(role: "assistant", content: msg.content)
            case .error: return nil
            }
        }

        isStreaming = true
        let assistantIndex = messages.count
        messages.append(ChatMessage(role: .assistant, content: ""))

        streamTask = Task {
            do {
                let stream = ClaudeAPIService.stream(
                    messages: apiMessages,
                    systemPrompt: context.systemPrompt
                )
                for try await text in stream {
                    messages[assistantIndex].content += text
                }
            } catch {
                let errorMessage = (error as? ClaudeAPIError)?.errorDescription
                    ?? "Something went wrong."
                messages.append(ChatMessage(role: .error, content: errorMessage))
            }
            isStreaming = false
        }
    }

    func cancel() {
        streamTask?.cancel()
        streamTask = nil
        isStreaming = false
    }
}
