import typer
from typer import Typer

app = typer.Typer()
other = Typer()


@app.command()
def create(name: str):
    print(name)


@other.command()
def delete(name: str):
    print(name)
