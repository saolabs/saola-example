import * as Saola from "@saolabs/client";
import Auth from "../../platforms/web/generated/js/web/modules/auth/index";
import Todos from "../../platforms/web/generated/js/web/modules/todos/index";
import Ui from "../../platforms/web/generated/js/web/modules/ui/index";
import Lamson from "../../platforms/web/generated/js/web/modules/lamson/index";
import Books from "../../platforms/web/generated/js/web/modules/books/index";
import { uiLibraryViews } from "../../platforms/web/generated/js/ui-libraries";

Object.assign(window, { Saola });
const envelope = JSON.parse(document.querySelector("#saola-initial-envelope")?.textContent ?? "{}");
void Saola.App.start({
  view: {
    container: "#app-root",
    registry: {
      "web.modules.auth.index": Auth,
      "web.modules.todos.index": Todos,
      "web.modules.ui.index": Ui,
      "web.modules.lamson.index": Lamson,
      "web.modules.books.index": Books,
      ...uiLibraryViews,
    },
    initialData: envelope.data,
  },
});
