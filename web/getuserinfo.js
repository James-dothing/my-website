(async () => {
    const response = await fetch("https://ipapi.co/json/");
    const data = await response.json();
    console.log("IPAPI response:", data);
    const result = await fetch("/userinfo", {
        method: "POST",
        headers: {
            "Content-Type": "application/json"
        },
        body: JSON.stringify({
            ip: data.ip,
            city: data.city,
            region: data.region,
            country: data.country_name
        })
    });
})();