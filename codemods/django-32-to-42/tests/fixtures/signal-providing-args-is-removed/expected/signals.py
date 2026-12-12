from django.dispatch import Signal

order_placed = Signal()
order_paid = Signal()
order_shipped = Signal(use_caching=True)
