import * as Saola from "@saolabs/client";
import Todo from "../saola/web/themes/default/views/todo.generated";

Object.assign(window, { Saola });
const envelope = JSON.parse(document.querySelector("#saola-initial-envelope")?.textContent ?? "{}");
void Saola.App.start({
  view: {
    container: "#app-root",
    registry: { "web.todo": Todo },
    initialData: envelope.data,
  },
});
