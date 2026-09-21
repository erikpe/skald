"""Print the exact deep-indexed-array witness used by generative_robustness.rs."""

import sys


def generate(depth: int) -> str:
    array_type = "i64"
    expression = "42"
    observation = ""
    for level in range(depth):
        array_type += "[]"
        element = f"{expression} + index_{level}" if level == 0 else expression
        expression = f"{array_type}(1u; index_{level} => {element})"
        observation += "[0]"
    return (
        f"fn main() -> i64 {{ var values: {array_type} = {expression}; "
        f"return values{observation}; }}"
    )


if __name__ == "__main__":
    print(generate(int(sys.argv[1])))
