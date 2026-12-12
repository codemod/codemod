import configparser


def load(path):
    parser = configparser.ConfigParser()
    with open(path) as file:
        parser.read_file(file, source=path)
    return parser
