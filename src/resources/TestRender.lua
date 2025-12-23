function start(placeid, port, baseurl) -- * compat only
end

local x, y = ...

print("Generating thumbnail of size: " .. tostring(x) .. "x" .. tostring(y))
game:GetService("ScriptContext").ScriptsDisabled = true
print("Creating local player")
local plr = game.Players:CreateLocalPlayer(0)
print("Loading character")
plr:LoadCharacter(false)
for i, v in pairs(plr.Character:GetChildren()) do
    print("Processing character child: " .. v.ClassName .. " - " .. v.Name)
    if v:IsA("Tool") then
        print("Adjusting Right Shoulder angle")
        plr.Character.Torso["Right Shoulder"].CurrentAngle = math.pi / 2
    end
end
print("Generating thumbnail")
local success, render = pcall(function()
    return game:GetService("ThumbnailGenerator"):Click("PNG", x, y, true)
end)
if not success or not render then
    print("Failed to generate thumbnail")
    render = nil
end

print("Render done")
return render