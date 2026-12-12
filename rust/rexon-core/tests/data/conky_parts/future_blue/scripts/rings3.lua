-- Excerpt of Future Blue Conky, scripts/rings3.lua (see ../../SOURCES.txt).
--[[ a help line like the ones of these ring scripts, to check that comments are skipped:
			  for example for {$cpu cpu0}, just write name="cpu"
]]
settings_table = {
    { name="exec python ~/.Conky/future_blue/scripts/conkyExaile.py" },
}
function conky_main_rings()
    if tonumber(conky_parse('${updates}'))>3 then
        value = tonumber(conky_parse(string.format('${%s %s}', t.name, t.arg)))
    end
end
