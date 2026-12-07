import { Order } from "orm";
import { CustomerProfile, clean } from "./helpers";

export function checkout(profile, user, first, raw, dirty, addr) {
  const order = Order.create({ shippingAddress: profile.shippingAddress });
  const total = order.total;
  const email = user.email.toLowerCase();
  const joined = [first, "x"].join(", ");
  const text = `${raw}!`;
  const cleaned = clean(dirty);
  const built = new CustomerProfile(addr);
  return [total, email, joined, text, cleaned, built];
}

export function ask(payload, client) {
  const query = (payload.get("query") ?? "").trim();
  const promptMessages = [];
  promptMessages.push({ role: "user", content: query });
  return client.chat(promptMessages);
}
