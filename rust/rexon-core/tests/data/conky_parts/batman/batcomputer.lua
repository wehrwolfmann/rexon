-- Excerpt of the Batman conky theme, batcomputer.lua (see ../SOURCES.txt).
local function safe_parse(expr, default)
    local ok, result = pcall(function() return conky_parse(expr) end)
    if ok and result and result ~= '' then return result end
    return default
end

local function safe_number(expr, default)
    local v = tonumber(safe_parse(expr, nil))
    if v == nil then return default end
    return v
end
local function update()
    state.mem_str = safe_parse('${mem}', state.mem_str)
    state.memmax_str = safe_parse('${memmax}', state.memmax_str)
    state.memfree_str = safe_parse('${memfree}', state.memfree_str)
    state.disk_used_str = safe_parse('${fs_used /}', state.disk_used_str)
    state.disk_size_str = safe_parse('${fs_size /}', state.disk_size_str)

    local b = nil
    if CFG.HAS_BATTERY then
        b = tonumber(safe_parse('${battery_percent ' .. CFG.BATTERY_DEVICE .. '}', nil))
    end
    state.battery = b

    state.uptime = safe_parse('${uptime_short}', state.uptime)
    state.hostname = safe_parse('${nodename}', state.hostname)
    state.kernel = safe_parse('${kernel}', state.kernel)
    state.processes = safe_parse('${processes}', state.processes)
end
local function interfaces()
    local p = io.popen('ls /sys/class/net 2>/dev/null')
end
