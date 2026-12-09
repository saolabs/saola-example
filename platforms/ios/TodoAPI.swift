import Foundation

struct Todo: Decodable, Identifiable {
    let id: Int
    let title: String
    let done: Bool
}

struct TodoAPI {
    private let baseURL = URL(string: "http://127.0.0.1:8000/api/todos")!

    func list() async throws -> [Todo] {
        try JSONDecoder().decode([Todo].self, from: await send("", method: "GET"))
    }

    func add(title: String) async throws -> Todo {
        let data = try JSONEncoder().encode(["title": title])
        return try JSONDecoder().decode(Todo.self, from: await send("", method: "POST", body: data))
    }

    func setDone(_ item: Todo) async throws -> Todo {
        let data = try JSONEncoder().encode(["done": !item.done])
        return try JSONDecoder().decode(Todo.self, from: await send("/\(item.id)", method: "PATCH", body: data))
    }

    func remove(_ item: Todo) async throws {
        _ = try await send("/\(item.id)", method: "DELETE")
    }

    private func send(_ path: String, method: String, body: Data? = nil) async throws -> Data {
        let url = URL(string: baseURL.absoluteString + path)!
        var request = URLRequest(url: url, timeoutInterval: 10)
        request.httpMethod = method
        request.httpBody = body
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        if body != nil {
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        }
        let (data, response) = try await URLSession.shared.data(for: request)
        guard let http = response as? HTTPURLResponse, (200..<300).contains(http.statusCode) else {
            throw URLError(.badServerResponse)
        }
        return data
    }
}
