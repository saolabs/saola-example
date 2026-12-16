import SwiftUI
import SaolaNative

@main
struct SaolaNativeTodoApp: App {
    init() {
        SaolaGenerated.boot()
    }

    var body: some Scene {
        WindowGroup {
            SaolaRoot(initial: SaolaGenerated.initial) { route in
                SaolaGenerated.screen(route)
            }
        }
        #if os(macOS)
        .defaultSize(width: 1100, height: 760)
        #endif
    }
}
