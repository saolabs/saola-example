import * as Saola from "@saolabs/client";
import Auth from "../../platforms/web/generated/js/web/modules/auth/index";
import Todos from "../../platforms/web/generated/js/web/modules/todos/index";

Object.assign(window, { Saola });
const envelope = JSON.parse(document.querySelector("#saola-initial-envelope")?.textContent ?? "{}");
void Saola.App.start({
  view: {
    container: "#app-root",
    registry: {
      "web.modules.auth.index": Auth,
      "web.modules.todos.index": Todos,
    },
    initialData: envelope.data,
  },
});
