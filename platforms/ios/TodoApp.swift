import SwiftUI

@main
struct TodoApp: App {
    var body: some Scene {
        WindowGroup { TodoScreen() }
    }
}

struct TodoScreen: View {
    @State private var items: [Todo] = []
    @State private var draft = ""
    @State private var pending = false
    private let api = TodoAPI()
    @State private var failure: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text("CÔNG VIỆC CÁ NHÂN").font(.caption.weight(.semibold))
            Text("Việc cần làm").font(.largeTitle.bold()).accessibilityAddTraits(.isHeader)
            Text("\(items.filter(\.done).count)/\(items.count) đã xong")
                .foregroundStyle(.secondary)
            Divider()
            Text("Việc mới").font(.headline)
            HStack {
                TextField("Việc mới", text: $draft)
                    .textFieldStyle(.roundedBorder)
                    .onSubmit(add)
                Button("Thêm", action: add)
                    .buttonStyle(.borderedProminent)
                    .disabled(pending || draft.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
            }
            if let failure {
                Text(failure).foregroundStyle(.red)
            }
            if items.isEmpty {
                Text("Chưa có việc nào.").foregroundStyle(.secondary)
            }
            List(items) { item in
                HStack {
                    Button {
                        perform {
                            let updated = try await api.setDone(item)
                            items = items.map { $0.id == updated.id ? updated : $0 }
                        }
                    } label: {
                        Label {
                            Text(item.title).strikethrough(item.done)
                        } icon: {
                            Image(systemName: item.done ? "checkmark.circle.fill" : "circle")
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    .buttonStyle(.plain)
                    .accessibilityValue(item.done ? "Đã xong" : "Chưa xong")

                    Button("Xóa", role: .destructive) {
                        perform {
                        try await api.remove(item)
                        items.removeAll { $0.id == item.id }
                    }
                    }
                    .buttonStyle(.borderless)
                    .accessibilityLabel("Xóa \(item.title)")
                }
                .frame(minHeight: 44)
            }
            .listStyle(.plain)
            .disabled(pending)
            Button("Tải lại danh sách") { reload() }.disabled(pending)
        }
        .padding(24)
        .frame(maxWidth: 620)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .onAppear { reload() }
    }

    private func reload() {
        perform { items = try await api.list() }
    }

    private func add() {
        let title = draft
        guard !title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return }
        perform {
            items.append(try await api.add(title: title))
            if draft == title { draft = "" }
        }
    }

    private func perform(_ action: @escaping @MainActor () async throws -> Void) {
        guard !pending else { return }
        pending = true
        Task { @MainActor in
            defer { pending = false }
            do {
                try await action()
                failure = nil
            } catch {
                failure = "Không thể lấy dữ liệu hoặc lưu thay đổi. Kiểm tra máy chủ rồi thử lại."
            }
        }
    }
}
