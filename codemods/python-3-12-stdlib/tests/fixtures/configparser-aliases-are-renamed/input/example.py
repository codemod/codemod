import configparser


def load(path):
    parser = configparser.SafeConfigParser()
    with open(path) as file:
        parser.readfp(file, filename=path)
    return parser
