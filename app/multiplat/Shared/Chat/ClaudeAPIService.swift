// app/multiplat/Shared/Chat/ClaudeAPIService.swift

import Foundation
import KitchenCommon

enum ClaudeAPIError: Error, LocalizedError {
    case noAPIKey
    case invalidKey
    case networkError(Error)
    case apiError(String)

    var errorDescription: String? {
        switch self {
        case .noAPIKey:
            return "No API key configured. Add your Claude API key in Settings."
        case .invalidKey:
            return "Invalid API key — update it in Settings."
        case .networkError(let error):
            return "Couldn't connect — \(error.localizedDescription)"
        case .apiError(let message):
            return message
        }
    }
}

struct ClaudeMessage {
    let role: String // "user" or "assistant"
    let content: String
}

class ClaudeAPIService {

    private static let apiURL = URL(string: "https://api.anthropic.com/v1/messages")!
    private static let model = "claude-sonnet-4-6"
    private static let maxTokens = 1024
    private static let apiVersion = "2023-06-01"
    static let keychainKey = "com.flavor.claude-api-key"

    static func hasAPIKey() -> Bool {
        KeychainService.read(key: keychainKey) != nil
    }

    static func stream(
        messages: [ClaudeMessage],
        systemPrompt: String
    ) -> AsyncThrowingStream<String, Error> {
        AsyncThrowingStream { continuation in
            Task {
                do {
                    guard let apiKey = KeychainService.read(key: keychainKey) else {
                        throw ClaudeAPIError.noAPIKey
                    }

                    var request = URLRequest(url: apiURL)
                    request.httpMethod = "POST"
                    request.setValue("application/json", forHTTPHeaderField: "Content-Type")
                    request.setValue(apiKey, forHTTPHeaderField: "x-api-key")
                    request.setValue(apiVersion, forHTTPHeaderField: "anthropic-version")

                    let body: [String: Any] = [
                        "model": model,
                        "max_tokens": maxTokens,
                        "stream": true,
                        "system": systemPrompt,
                        "messages": messages.map { ["role": $0.role, "content": $0.content] }
                    ]
                    request.httpBody = try JSONSerialization.data(withJSONObject: body)

                    let (bytes, response) = try await URLSession.shared.bytes(for: request)

                    guard let httpResponse = response as? HTTPURLResponse else {
                        throw ClaudeAPIError.networkError(
                            NSError(domain: "ClaudeAPI", code: -1,
                                    userInfo: [NSLocalizedDescriptionKey: "Invalid response"]))
                    }

                    if httpResponse.statusCode == 401 {
                        throw ClaudeAPIError.invalidKey
                    }

                    if httpResponse.statusCode == 429 {
                        throw ClaudeAPIError.apiError("Too many requests — try again in a moment.")
                    }

                    guard httpResponse.statusCode == 200 else {
                        // Read error body for details
                        var errorBody = ""
                        for try await line in bytes.lines {
                            errorBody += line
                        }
                        if let data = errorBody.data(using: .utf8),
                           let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                           let error = json["error"] as? [String: Any],
                           let message = error["message"] as? String {
                            throw ClaudeAPIError.apiError(message)
                        }
                        throw ClaudeAPIError.apiError("API error (HTTP \(httpResponse.statusCode))")
                    }

                    for try await line in bytes.lines {
                        try Task.checkCancellation()
                        if line.hasPrefix("data: ") {
                            let jsonString = String(line.dropFirst(6))
                            guard let data = jsonString.data(using: .utf8),
                                  let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
                                continue
                            }

                            let eventType = json["type"] as? String

                            if eventType == "content_block_delta",
                               let delta = json["delta"] as? [String: Any],
                               let text = delta["text"] as? String {
                                continuation.yield(text)
                            }

                            if eventType == "message_stop" {
                                break
                            }

                            if eventType == "error",
                               let error = json["error"] as? [String: Any],
                               let message = error["message"] as? String {
                                throw ClaudeAPIError.apiError(message)
                            }
                        }
                    }

                    continuation.finish()
                } catch let error as ClaudeAPIError {
                    continuation.finish(throwing: error)
                } catch {
                    continuation.finish(throwing: ClaudeAPIError.networkError(error))
                }
            }
        }
    }
}
