-- Excerpt of Future Blue Conky, scripts/bargraph.lua (see ../../SOURCES.txt).
--[[ a help line like the ones of these ring scripts, to check that comments are skipped:
name	- the name of the conky variable to display, for example for {$cpu cpu0}, just write name="cpu"
]]
settings_table = {
    { name="battery_percent" },
}
function conky_main_bars()
    if tonumber(conky_parse('${updates}'))>3 then
        value = tonumber(conky_parse(string.format('${%s %s}', t.name, t.arg)))
    end
end
