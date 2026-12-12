from django.dispatch import Signal

order_placed = Signal(providing_args=["order", "user"])
order_paid = Signal(
    providing_args=["order"],
)
order_shipped = Signal(use_caching=True, providing_args=["order"])
