.pragma library

function calculate(text) {
    if (text.length > 512 || !/[+*/^()-]/.test(text) || /[^\d.\s+*/^()-]/.test(text))
        return null;
    const tokens = text.match(/\d+(?:\.\d*)?|\.\d+|[^\s]/g);
    let index = 0;
    const precedence = {
        "+": 1,
        "-": 1,
        "*": 2,
        "/": 2,
        "^": 4
    };
    function expression(minimum) {
        const token = tokens[index++];
        let value;
        if (token === "(") {
            value = expression(1);
            if (tokens[index++] !== ")")
                return NaN;
        } else if (token === "+" || token === "-") {
            value = (token === "-" ? -1 : 1) * expression(3);
        } else
            value = Number(token);
        while (precedence[tokens[index]] >= minimum) {
            const operator = tokens[index++];
            const right = expression(precedence[operator] + (operator === "^" ? 0 : 1));
            switch (operator) {
            case "+":
                value += right;
                break;
            case "-":
                value -= right;
                break;
            case "*":
                value *= right;
                break;
            case "/":
                value /= right;
                break;
            case "^":
                value = Math.pow(value, right);
                break;
            }
            if (!Number.isFinite(value))
                return NaN;
        }
        return value;
    }
    const value = expression(1);
    if (index !== tokens.length || !Number.isFinite(value))
        return null;
    return String(Number.isSafeInteger(value) ? value : Number(value.toPrecision(15)));
}
