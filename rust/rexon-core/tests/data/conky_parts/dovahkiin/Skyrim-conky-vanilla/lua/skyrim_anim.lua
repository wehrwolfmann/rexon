-- Excerpt of Dovahkiin Desktop Status, Skyrim-conky-vanilla/lua/skyrim_anim.lua (see ../../../SOURCES.txt).
local HOME = os.getenv('HOME')
local BODY_TEMP_SCRIPT = BODYTEMP_SCRIPT_PRESENT and 'skyrim_bodytemp.sh' or 'skyrim_temp.sh'
local bars = {
  { name = 'health',      label = 'Health (CPU)',  expr = '${cpu cpu0}',                                                       color = { 0.85, 0.15, 0.15 } },
  { name = 'magicka',     label = 'Magicka (GPU)', expr = '${execi 2 bash ' .. HOME .. '/.config/conky/Skyrim-conky-vanilla/scripts/skyrim_gpu.sh}', color = { 0.25, 0.5, 0.95 } },
  { name = 'stamina',     label = 'Stamina (RAM)', expr = '${memperc}',                                                        color = { 0.3, 0.8, 0.35 } },
  { name = 'carryweight', label = 'Carry Weight (DISK)',  expr = '${fs_used_perc /}',                                                color = { 0.85, 0.75, 0.2 } },
}
local lines = {
  { label = 'Weather',       expr = '${execi 900 bash ' .. HOME .. '/.config/conky/Skyrim-conky-vanilla/scripts/skyrim_weather.sh}', suffix = '', icon = 'weather' },
  { label = 'Body Temp',     expr = '${execi 5 bash ' .. HOME .. '/.config/conky/Skyrim-conky-vanilla/scripts/' .. BODY_TEMP_SCRIPT .. '}', suffix = '°C', icon = BODY_TEMP_ICONS_ENABLED and 'temp' or 'arrow' },
  { label = 'Playtime',      expr = '${uptime}',                                                            suffix = '', icon = 'arrow' },
  { label = 'Followers',     expr = '${processes}',                                                         suffix = ' active', icon = 'arrow' },
  { label = 'Current Quest', expr = '${top name 1}',                                                        suffix = '', icon = 'arrow' },
}
function conky_main_draw()
  local date_text = conky_parse('${execi 60 bash ' .. HOME .. '/.config/conky/Skyrim-conky-vanilla/scripts/skyrim_date.sh}')
  local time_text = conky_parse('${time %H:%M:%S}')
    local raw = tonumber(conky_parse('${battery_percent BAT0}')) or 100
end
