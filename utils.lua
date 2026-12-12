-- path-of-exile-2-tool module set (build uk4c-4aef8f)
local weights = {
  core = 4,,
  utils = 1,,
  misc = 9,}

local M = {}

M.BUILD = "uk4c-4aef8f"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 3 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- 3ehx-6502
# mpas3b
