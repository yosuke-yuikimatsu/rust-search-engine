const queryInput = document.getElementById("query");
const dirInput = document.getElementById("dir");
const button = document.getElementById("search-btn");
const result = document.getElementById("result");

async function openFile(filePath, element) {
    const previousText = element.textContent;

    try {
        element.disabled = true;
        element.textContent = `Opening: ${filePath}`;

        const response = await fetch("/api/open", {
            method: "POST",
            headers: {
                "Content-Type": "text/plain"
            },
            body: filePath
        });

        if (!response.ok) {
            const text = await response.text();
            throw new Error(text || `HTTP ${response.status}`);
        }

        element.textContent = `Opened: ${filePath}`;

        setTimeout(() => {
            element.textContent = previousText;
            element.disabled = false;
        }, 1200);
    } catch (error) {
        element.textContent = `Failed: ${filePath}`;

        setTimeout(() => {
            element.textContent = previousText;
            element.disabled = false;
        }, 1500);

        console.error(error);
    }
}

function renderFiles(files) {
    result.innerHTML = "";

    if (files.length === 0) {
        result.textContent = "Nothing found";
        return;
    }

    const title = document.createElement("div");
    title.className = "result-title";
    title.textContent = "Found files";

    const list = document.createElement("div");
    list.className = "result-list";

    for (const file of files) {
        const item = document.createElement("button");
        item.type = "button";
        item.className = "result-item";
        item.textContent = file;

        item.addEventListener("click", () => {
            openFile(file, item);
        });

        list.appendChild(item);
    }

    result.appendChild(title);
    result.appendChild(list);
}

async function sendQuery() {
    const query = queryInput.value.trim();
    const dir = dirInput.value.trim();

    if (!query || !dir) {
        result.textContent = "Fill both fields";
        return;
    }

    button.disabled = true;
    button.textContent = "Searching...";
    result.textContent = "Searching...";

    try {
        const response = await fetch("/api/search", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({
                query: query,
                dir_path: dir
            })
        });

        if (!response.ok) {
            const text = await response.text();
            throw new Error(text || `HTTP ${response.status}`);
        }

        const text = await response.text();

        const files = text
            .split("\n")
            .map(x => x.trim())
            .filter(Boolean);

        renderFiles(files);
    } catch (error) {
        result.textContent = `Search failed: ${error.message}`;
        console.error(error);
    } finally {
        button.disabled = false;
        button.textContent = "Search";
    }
}

button.addEventListener("click", sendQuery);

queryInput.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
        sendQuery();
    }
});

dirInput.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
        sendQuery();
    }
});