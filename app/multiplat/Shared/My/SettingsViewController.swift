// app/multiplat/Shared/My/SettingsViewController.swift

import UIKit
import KitchenCommon

class SettingsViewController: UITableViewController {

    private static var keychainKey: String { ClaudeAPIService.keychainKey }

    private let apiKeyField: UITextField = {
        let tf = UITextField()
        tf.placeholder = "sk-ant-..."
        tf.isSecureTextEntry = true
        tf.autocorrectionType = .no
        tf.autocapitalizationType = .none
        tf.clearButtonMode = .whileEditing
        tf.returnKeyType = .done
        return tf
    }()

    private var statusLabel: UILabel = {
        let label = UILabel()
        label.font = .preferredFont(forTextStyle: .footnote)
        label.textColor = .secondaryLabel
        return label
    }()

    init() {
        super.init(style: .insetGrouped)
    }

    required init?(coder: NSCoder) {
        fatalError()
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        navigationItem.title = "Settings"
        navigationItem.largeTitleDisplayMode = .never

        tableView.register(UITableViewCell.self, forCellReuseIdentifier: "cell")

        apiKeyField.addTarget(self, action: #selector(textFieldDidChange), for: .editingChanged)
        apiKeyField.delegate = self

        if let existing = KeychainService.read(key: Self.keychainKey) {
            apiKeyField.text = existing
            statusLabel.text = "Key saved"
            statusLabel.textColor = .systemGreen
        }
    }

    // MARK: - Table

    override func numberOfSections(in tableView: UITableView) -> Int { 1 }

    override func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int { 1 }

    override func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        "Claude API Key"
    }

    override func tableView(_ tableView: UITableView, titleForFooterInSection section: Int) -> String? {
        "Get your API key from console.anthropic.com"
    }

    override func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: "cell", for: indexPath)
        cell.selectionStyle = .none

        guard apiKeyField.superview == nil else { return cell }

        apiKeyField.translatesAutoresizingMaskIntoConstraints = false
        statusLabel.translatesAutoresizingMaskIntoConstraints = false

        cell.contentView.addSubview(apiKeyField)
        cell.contentView.addSubview(statusLabel)

        NSLayoutConstraint.activate([
            apiKeyField.leadingAnchor.constraint(equalTo: cell.contentView.layoutMarginsGuide.leadingAnchor),
            apiKeyField.trailingAnchor.constraint(equalTo: cell.contentView.layoutMarginsGuide.trailingAnchor),
            apiKeyField.topAnchor.constraint(equalTo: cell.contentView.topAnchor, constant: 10),

            statusLabel.leadingAnchor.constraint(equalTo: apiKeyField.leadingAnchor),
            statusLabel.trailingAnchor.constraint(equalTo: apiKeyField.trailingAnchor),
            statusLabel.topAnchor.constraint(equalTo: apiKeyField.bottomAnchor, constant: 4),
            statusLabel.bottomAnchor.constraint(equalTo: cell.contentView.bottomAnchor, constant: -10),
        ])

        return cell
    }

    // MARK: - Save

    @objc private func textFieldDidChange() {
        statusLabel.text = nil
    }

    private func saveKey() {
        guard let key = apiKeyField.text, !key.isEmpty else {
            KeychainService.delete(key: Self.keychainKey)
            statusLabel.text = "Key removed"
            statusLabel.textColor = .secondaryLabel
            return
        }

        do {
            try KeychainService.save(key: Self.keychainKey, value: key)
            statusLabel.text = "Validating..."
            statusLabel.textColor = .secondaryLabel
            validateKey(key)
        } catch {
            statusLabel.text = "Failed to save"
            statusLabel.textColor = .systemRed
        }
    }

    private func validateKey(_ key: String) {
        // Make a lightweight API call to verify the key works
        var request = URLRequest(url: URL(string: "https://api.anthropic.com/v1/messages")!)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue(key, forHTTPHeaderField: "x-api-key")
        request.setValue("2023-06-01", forHTTPHeaderField: "anthropic-version")
        let body: [String: Any] = [
            "model": "claude-sonnet-4-6-20250514",
            "max_tokens": 1,
            "messages": [["role": "user", "content": "hi"]]
        ]
        request.httpBody = try? JSONSerialization.data(withJSONObject: body)

        URLSession.shared.dataTask(with: request) { [weak self] _, response, error in
            DispatchQueue.main.async {
                guard let self = self else { return }
                if let error = error {
                    self.statusLabel.text = "Network error: \(error.localizedDescription)"
                    self.statusLabel.textColor = .systemRed
                    return
                }
                guard let http = response as? HTTPURLResponse else { return }
                if http.statusCode == 401 {
                    self.statusLabel.text = "Invalid API key"
                    self.statusLabel.textColor = .systemRed
                    KeychainService.delete(key: Self.keychainKey)
                } else if http.statusCode == 200 || http.statusCode == 400 {
                    // 200 = valid, 400 = valid key but bad request (still proves auth works)
                    self.statusLabel.text = "Key saved and verified"
                    self.statusLabel.textColor = .systemGreen
                } else {
                    self.statusLabel.text = "Key saved (could not verify: HTTP \(http.statusCode))"
                    self.statusLabel.textColor = .systemOrange
                }
            }
        }.resume()
    }
}

extension SettingsViewController: UITextFieldDelegate {
    func textFieldShouldReturn(_ textField: UITextField) -> Bool {
        textField.resignFirstResponder()
        saveKey()
        return true
    }

    func textFieldDidEndEditing(_ textField: UITextField) {
        saveKey()
    }
}
