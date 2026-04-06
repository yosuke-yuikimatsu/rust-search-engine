const input = document.getElementById("query");
const button = document.getElementById("search-btn");
const result = document.getElementById("result");

function sendQuery() {
    const query = input.value.trim();

    if (!query) {
        return;
    }

    fetch("/api/search_llm", {
        method: "POST",
        headers: {
            "Content-Type": "text/plain"
        },
        body: query
    })
    .then(response => response.text())
    .then(data => {result.textContent = data})
    .catch(error => {result.textContent = "Failed to search for query", console.error(error)});
}

button.addEventListener("click", sendQuery);

input.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
        sendQuery();
    }
});