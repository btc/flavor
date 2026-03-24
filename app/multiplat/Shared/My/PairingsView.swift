//
//  PairingsView.swift
//  MVP1 (iOS)
//
//  Created by Claude on 7/5/25.
//

import SwiftUI
import KitchenCommon

struct PairingsView: View {
    @EnvironmentObject private var store: Store
    @State private var pairings: [(PID, [GID])] = []
    @State private var isLoading = true
    @State private var errorMessage: String?
    @State private var pendingDeletion: (index: Int, pairing: (PID, [GID]))?
    @State private var undoTask: Task<Void, Never>?
    
    var body: some View {
        NavigationView {
            Group {
                if isLoading {
                    ProgressView("Loading pairings...")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else if pairings.isEmpty {
                    VStack {
                        Image(systemName: "heart.text.square")
                            .font(.system(size: 48))
                            .foregroundColor(.gray)
                        Text("No pairings yet")
                            .font(.title2)
                            .foregroundColor(.secondary)
                        Text("Start creating pairings to see them here")
                            .font(.body)
                            .foregroundColor(.secondary)
                            .multilineTextAlignment(.center)
                    }
                    .padding()
                } else {
                    List {
                        ForEach(Array(pairings.enumerated()), id: \.element.0) { index, pairing in
                            PairingRowView(
                                pairingID: pairing.0,
                                ingredientIDs: pairing.1
                            )
                        }
                        .onDelete(perform: deletePairing)
                    }
                    .listStyle(PlainListStyle())
                    .overlay(alignment: .bottom) {
                        if pendingDeletion != nil {
                            HStack {
                                Text("Pairing deleted")
                                    .foregroundColor(.white)
                                Spacer()
                                Text("Undo")
                                    .fontWeight(.semibold)
                                    .foregroundColor(.accentColor)
                                    .onTapGesture {
                                        undoDelete()
                                    }
                            }
                            .padding(.horizontal, 16)
                            .padding(.vertical, 12)
                            .background(Color(.systemGray6).opacity(0.95))
                            .background(.ultraThinMaterial)
                            .cornerRadius(12)
                            .padding(.horizontal, 16)
                            .padding(.bottom, 16)
                            .transition(.move(edge: .bottom).combined(with: .opacity))
                        }
                    }
                }
            }
            .navigationTitle("My Pairings")
            .navigationBarTitleDisplayMode(.large)
            .task {
                await loadPairings()
            }
            .refreshable {
                await loadPairings()
            }
            .onDisappear {
                commitPendingDeletionSync()
            }
            .alert("Error", isPresented: .constant(errorMessage != nil)) {
                Button("OK") {
                    errorMessage = nil
                }
            } message: {
                if let errorMessage = errorMessage {
                    Text(errorMessage)
                }
            }
        }
    }
    
    private func loadPairings() async {
        // Commit any pending deletion before reloading
        commitPendingDeletionSync()
        isLoading = true
        errorMessage = nil
        
        do {
            let loadedPairings = try await Task.detached {
                try store.getAllPairings()
            }.value
            
            await MainActor.run {
                self.pairings = loadedPairings
                self.isLoading = false
            }
        } catch {
            await MainActor.run {
                self.errorMessage = "Failed to load pairings: \(error.localizedDescription)"
                self.isLoading = false
            }
        }
    }

    private func deletePairing(at offsets: IndexSet) {
        guard let index = offsets.first else { return }

        // Commit any previous pending deletion immediately
        commitPendingDeletionSync()

        let pairing = pairings[index]
        withAnimation {
            pairings.remove(at: index)
            pendingDeletion = (index: index, pairing: pairing)
        }

        undoTask = Task {
            try? await Task.sleep(nanoseconds: 3_000_000_000)
            guard !Task.isCancelled else { return }
            commitPendingDeletionSync()
        }
    }

    /// Commits the pending deletion to the database and clears undo state.
    /// Safe to call when there is no pending deletion (no-op).
    private func commitPendingDeletionSync() {
        guard let pending = pendingDeletion else { return }
        undoTask?.cancel()
        undoTask = nil
        let pid = pending.pairing.0
        withAnimation {
            pendingDeletion = nil
        }
        Task.detached {
            do {
                try store.removePairing(id: pid)
            } catch {
                print("Failed to delete pairing \(pid):", error)
            }
        }
    }

    private func undoDelete() {
        undoTask?.cancel()
        undoTask = nil
        guard let pending = pendingDeletion else { return }
        withAnimation {
            let insertIndex = min(pending.index, pairings.count)
            pairings.insert(pending.pairing, at: insertIndex)
            pendingDeletion = nil
        }
    }
}

struct PairingRowView: View {
    let pairingID: PID
    let ingredientIDs: [GID]
    
    @State private var ingredientNames: [String] = []
    
    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            if ingredientNames.isEmpty {
                Text("Loading ingredients...")
                    .foregroundColor(.secondary)
            } else {
                Text(ingredientNames.joined(separator: ", "))
                    .font(.body)
                    .lineLimit(nil)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(.vertical, 4)
        .task {
            await loadIngredientNames()
        }
    }
    
    private func loadIngredientNames() async {
        let names = await Task.detached {
            ingredientIDs.map { gid in
                MatrixStore.ingredient(withGID: gid).titleNormalized
            }.sorted()
        }.value
        
        await MainActor.run {
            self.ingredientNames = names
        }
    }
}

#if DEBUG
struct PairingsView_Previews: PreviewProvider {
    static var previews: some View {
        PairingsView()
            .environmentObject(try! Store())
    }
}
#endif