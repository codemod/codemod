from orders.models import Order

from helpers import CustomerProfile, clean


def checkout(profile, user, names, raw, dirty, addr):
    order = Order.objects.create(shipping_address=profile.shipping_address)
    total = order.total
    email = user.email.lower()
    joined = ", ".join(names)
    text = "{}".format(raw)
    cleaned = clean(dirty)
    built = CustomerProfile(addr)
    return total, email, joined, text, cleaned, built


def ask(payload, client):
    query = payload.get("query", "").strip()
    prompt_messages = []
    prompt_messages.append({"role": "user", "content": query})
    return client.chat(prompt_messages)
