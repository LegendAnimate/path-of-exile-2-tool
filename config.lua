-- path-of-exile-2-tool module set (build uk4c-4aef8f)
local weights = {
  core = 3,,
  utils = 5,,
  misc = 1,}

local M = {}

M.BUILD = "uk4c-4aef8f"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 6 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- 98qq-4c25
# ywh29c
