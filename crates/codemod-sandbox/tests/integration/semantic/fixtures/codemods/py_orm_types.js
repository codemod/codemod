// Types the code shows where no library is installed: SQLAlchemy and Django
// ORM results take their model from the call, and a loop over a list of
// models walks models.
import { types } from "codemod:semantic";
import { equal, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const assigned = (root, name) =>
  root
    .root()
    .find({ rule: { pattern: name + " = $V" } })
    .field("left");
const typeOf = (node) => types("python").typeOf.get(node) ?? null;

onFile("api/tasks/generate_conversation_summary_task.py", () => {
  test("session.scalar(select(M)) is the model", (root) => {
    equal(typeOf(assigned(root, "conversation")), "Conversation");
  });

  test("scalars(select(M)).all() is a list of the model, its loop variable the model", (root) => {
    equal(typeOf(assigned(root, "messages")), "list[Message]");
    const message = root
      .root()
      .find({ rule: { kind: "for_statement" } })
      .field("left");
    equal(typeOf(message), "Message");
  });

  test("a selected column is not the model", (root) => {
    equal(typeOf(assigned(root, "column")), null);
  });
});

onFile("shop/views.py", () => {
  test("M.objects.get(...) is the model, .filter(...) a queryset of it", (root) => {
    equal(typeOf(assigned(root, "order")), "Order");
    equal(typeOf(assigned(root, "pending")), "QuerySet[Order]");
  });
});
