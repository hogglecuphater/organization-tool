const terminal = document.getElementById("terminal");

function print_to_terminal(value) {
    terminal.innerText += `\n${value}`
}

print_to_terminal(10)