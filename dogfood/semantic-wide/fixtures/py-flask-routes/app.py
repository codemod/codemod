from flask import Blueprint, Flask

app = Flask(__name__)
bp = Blueprint("auth", __name__)


@app.route("/")
def index():
    return "hi"


@bp.route("/login", methods=["POST"])
def login():
    return "ok"
