import SwiftUI
import SaolaKit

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
        .defaultSize(width: 480, height: 740)
        #endif
    }
}
