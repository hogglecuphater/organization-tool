const API_PATH = window.APP_CONFIG.apiPath;

async function heartbeat() {
    try {
        print_to_terminal(API_PATH + '/user_auth/heartbeat/helloworld')
        const response = await fetch(API_PATH + '/user_auth/heartbeat/helloworld');
        if (!response.ok) {
            throw new Error(`Heartbeat failed: ${response.status}`);
        }
        print_to_terminal("Succedded (somehow????)")
    } catch (error) {
        print_to_terminal("idk" + error)
    } finally {
        setTimeout(heartbeat, 15000);
    }
}

print_to_terminal("WOrking maybe")
// Start the loop immediately
heartbeat();