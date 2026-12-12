from app.models import User


def users():
    return User.query.order_by(User.name).all()


def user(user_id):
    return User.query.get_or_404(user_id)
