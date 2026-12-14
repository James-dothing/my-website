let adminPassword = null;
let visitors = [];
let currentPage = 1;
let totalRows = 0;
const PAGE_LIMIT = 50;
const login = document.getElementById("login");
const dashboard = document.getElementById("dashboard");
const error = document.getElementById("error");

document.getElementById("loginForm").addEventListener("submit", async (e) => {
    e.preventDefault();
    adminPassword = document.getElementById("password").value;
    const button = document.getElementById("loginButton");
    button.disabled = true;
    const success = await loadStats();

    if (success) {
        login.style.display = "none";
        dashboard.style.display = "block";

        document.getElementById("password").value = "";
        error.textContent = "";
    } else {
        adminPassword = null;
    }

    button.disabled = false;
    button.textContent = "Login";
});

async function loadStats() {
    error.textContent = "";

    try {
        const params = new URLSearchParams();
        params.set("page", currentPage);
        params.set("sort", document.getElementById("sort").value);
        const country = document.getElementById("country").value.trim();

        if (country) {
            params.set("country", country.replaceAll(" ", "--"));
        }

        const response = await fetch(`/statistics/get?${params.toString()}`,{method: "POST",headers: {"Authorization": adminPassword}});

        if (!response.ok) {
            if (response.status === 401) {error.textContent = "WRONG password, buddy";}
            else {error.textContent = `Server error: ${response.status}`;}

            return false;
        }
        const result = await response.json();
        visitors = result.data;
        totalRows = Number(result.rows);
        renderTable();

        return true;

    } catch (err) {
        const message = "Could not connect to server.";
        error.textContent = message;

        return false;
    }
}

document.getElementById("refreshButton").addEventListener("click", () => {
    loadStats();
});

document.getElementById("applyButton").addEventListener("click", () => {
    applyFilters();
});

document.getElementById("sort").addEventListener("change", () => {
    applyFilters();
});

async function applyFilters() {
    currentPage = 1;
    await loadStats();
}

document.getElementById("previousPage").addEventListener("click", () => {
    changePage(-1);
});

document.getElementById("nextPage").addEventListener("click", () => {
    changePage(1);
});

async function changePage(direction) {
    const totalPages = Math.max(1, Math.ceil(totalRows / PAGE_LIMIT));
    const newPage = currentPage + direction;
    
    if (newPage < 1 || newPage > totalPages) {
        return;
    }
    currentPage = newPage;
    await loadStats();
}

function parseTime(time) {
    if (time === null || time === undefined || time === "") {
        return 0;
    }

    const value = Number(time);

    if (Number.isFinite(value)) {
        return value < 100000000000
            ? value * 1000
            : value;
    }

    const parsed = Date.parse(time);

    return Number.isFinite(parsed) ? parsed : 0;
}

function formatTime(time) {
    const timestamp = parseTime(time);

    if (!timestamp) {
        return "Unknown";
    }

    return new Date(timestamp).toLocaleString("en-GB", {year: "numeric", month: "short", day: "2-digit", hour: "2-digit",  minute: "2-digit",
        second: "2-digit",
        hour12: false
    });
}

function renderTable() {
    const table = document.getElementById("visitorTable");
    table.innerHTML = "";

    visitors.forEach((visitor, index) => {
        const row = document.createElement("tr");
        const values = [(currentPage - 1) * PAGE_LIMIT + index + 1, visitor.ip, visitor.city, visitor.region, visitor.country, formatTime(visitor.time)];

        values.forEach(value => {
            const cell = document.createElement("td");
            cell.textContent = value ?? "Unknown";
            row.appendChild(cell);
        });
        table.appendChild(row);
    });
    if (visitors.length === 0) {
        const row = document.createElement("tr");
        const cell = document.createElement("td");
        cell.colSpan = 6;
        cell.className = "empty";
        cell.textContent = "No visitors found.";
        row.appendChild(cell);
        table.appendChild(row);
    }
    const totalPages = Math.max(1, Math.ceil(totalRows / PAGE_LIMIT));
    document.getElementById("pageInfo").textContent = `Page ${currentPage} / ${totalPages}`;
    document.getElementById("previousPage").disabled = currentPage <= 1;
    document.getElementById("nextPage").disabled = currentPage >= totalPages;
    document.getElementById("recordCount").textContent = `${visitors.length} records on this page,, ${totalRows.toLocaleString()} total`;
}
