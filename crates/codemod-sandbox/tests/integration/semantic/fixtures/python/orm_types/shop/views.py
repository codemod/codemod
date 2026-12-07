from shop.models import Order


def detail(pk):
    order = Order.objects.get(pk=pk)
    pending = Order.objects.filter(total=0)
    return order, pending
