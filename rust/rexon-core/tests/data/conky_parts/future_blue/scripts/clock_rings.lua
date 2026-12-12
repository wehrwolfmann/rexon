-- Excerpt of Future Blue Conky, scripts/clock_rings.lua (see ../../SOURCES.txt).
--[[ a help line like the ones of these ring scripts, to check that comments are skipped:
    for example for {$cpu cpu0}, just write name="cpu"
]]
settings_table = {
    { name='time' },
    { name='time' },
    { name='time' },
}
function conky_clock_rings()
    if tonumber(conky_parse('${updates}'))>3 then
        value = tonumber(conky_parse(string.format('${%s %s}', t.name, t.arg)))
    end
end
