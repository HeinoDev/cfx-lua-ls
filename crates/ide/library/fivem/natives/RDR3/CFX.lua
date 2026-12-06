---@meta

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDD76B263)  
---Resets the screen's draw-origin which was changed by the function [`SET_DRAW_ORIGIN`](#\_0xE10198D5) back to `x=0, y=0`. See [`SET_DRAW_ORIGIN`](#\_0xE10198D5) for further information.
function ClearDrawOrigin() end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8B25BC20)  
---In compare to `0x31DC8D3F216D8509` return true if texture its created when `0x31DC8D3F216D8509` return true if you put there any id in valid range
---@param textureId integer
---@return boolean
function DoesTextureExist(textureId) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCD4D9DD5)  
---This native does not have an official description.
---@param x1 number
---@param y1 number
---@param z1 number
---@param x2 number
---@param y2 number
---@param z2 number
---@param red integer
---@param green integer
---@param blue integer
---@param alpha integer
function DrawBox(x1, y1, z1, x2, y2, z2, red, green, blue, alpha) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB3426BCC)  
---This native does not have an official description.
---@param x1 number
---@param y1 number
---@param z1 number
---@param x2 number
---@param y2 number
---@param z2 number
---@param red integer
---@param green integer
---@param blue integer
---@param alpha integer
function DrawLine(x1, y1, z1, x2, y2, z2, red, green, blue, alpha) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xABD19253)  
---This native does not have an official description.
---@param x1 number
---@param y1 number
---@param z1 number
---@param x2 number
---@param y2 number
---@param z2 number
---@param x3 number
---@param y3 number
---@param z3 number
---@param red integer
---@param green integer
---@param blue integer
---@param alpha integer
function DrawPoly(x1, y1, z1, x2, y2, z2, x3, y3, z3, red, green, blue, alpha) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2CA8F641)  
---Gets the current aspect ratio
---
---```lua
---local ratio = GetAspectRatio()
---print(string.format("%.2f", ratio))
---```
---@return number
function GetAspectRatio() end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xADA7DB9D)  
---Returns whether a specific client configuration flag is currently enabled.
---You can find a list of configuration flags in [`SET_CLIENT_CONFIG_BOOL`](#\_0xD174EF7E).
---@param flagIndex integer
---@return boolean
function GetClientConfigBool(flagIndex) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x337F0116)  
---Gets the current screen resolution.
---
---```lua
---local  width, height = GetCurrentScreenResolution()
---print(string.format("Current screen resolution: %dx%d", width, height))
---
---```
---@return integer, integer
function GetCurrentScreenResolution() end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA6FF71C9)  
---Get the minimap type:
---
---```
---0 = Off,
---1 = Regular,
---2 = Expanded,
---3 = Simple,
---```
---@return integer
function GetMinimapType() end

---**`CFX` `server`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDD31EC4E)  
---This native does not have an official description.
---@param ped integer
---@return integer
function GetMount(ped) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9C5E7C9C)  
---Returns the bone matrix of the specified bone id. usefull for entity attachment
---@param ped integer
---@param boneId integer
---@return vector3, vector3, vector3, vector3
function GetPedBoneMatrix(ped, boneId) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA0F3B420)  
---This native does not have an official description.
---@param ped integer
---@return number
function GetPedScale(ped) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF402C171)  
---This native does not have an official description.
---@param ped integer
---@return number
function GetPedWetness(ped) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2545ADE0)  
---This native does not have an official description.
---@param ped integer
---@return number
function GetPedWetnessHeight(ped) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4301E10C)  
---Returns the result of a shape test, also returning the material of any touched surface.
---
---When used with an asynchronous shape test, this native should be looped until returning 0 or 2, after which the handle is invalidated.
---
---Unless the return value is 2, the other return values are undefined.
---@param shapeTestHandle integer
---@return integer, boolean, vector3, vector3, integer, integer
function GetShapeTestResultIncludingMaterial(shapeTestHandle) end

---**`CFX` `server`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x43103006)  
---This native does not have an official description.
---@param ped integer
---@return boolean
function IsPedOnMount(ped) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1E2E3177)  
---This native does not have an official description.
---@param netId integer
---@return boolean
function NetworkDoesEntityExistWithNetworkId(netId) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x49C1F6DC)  
---Registers a keymap that will be triggered whenever `rawKeyIndex` is pressed or released.
---
---`onKeyUp` and `onKeyDown` will not provide any arguments.
---
---```ts
---function onStateChange();
---```
---@param keymapName string
---@param onKeyDown function
---@param onKeyUp function
---@param rawKeyIndex integer
---@param canBeDisabled boolean
function RegisterRawKeymap(keymapName, onKeyDown, onKeyUp, rawKeyIndex, canBeDisabled) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6E38C1B9)  
---Remaps the keymap bound to `keymapName` to `newRawKeyIndex`
---
---Virtual key codes can be found [here](https://learn.microsoft.com/en-us/windows/win32/inputdev/virtual-key-codes)
---@param keymapName string
---@param newRawKeyIndex integer
function RemapRawKeymap(keymapName, newRawKeyIndex) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1582C7F2)  
---Removes the specified texture and remove it from the ped.
---Unlike `0x6BEFAA907B076859` which only marks the texture as "can be reused" (and keeps it until will be reused), this function deletes it right away. Can fix some sync issues. `DOES_TEXTURE_EXIST` can be use to wait until fully unloaded by game
---
---```lua
---RemoveTexture(textureId)
---while DoesTextureExist(textureId) do 
---    Wait(0)
---end
---```
---@param textureId integer
function RemoveTexture(textureId) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC44C2F44)  
---This native does not have an official description.
---@param toggle boolean
function SetBackfaceculling(toggle) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD174EF7E)  
---```cpp
---enum ClientConfigFlag
---{
---    WeaponsNoAutoReload = 0,
---	UIVisibleWhenDead = 1,
---	DisableDeathAudioScene = 2,
---	DisableRemoteAttachments = 3
---}
---```
---
---Sets the value of a client configuration flag.
---This native allows enabling or disabling specific one-time client-side features.
---@param flagIndex integer
---@param enabled boolean
function SetClientConfigBool(flagIndex, enabled) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8A7A8DAC)  
---This native does not have an official description.
---@param x number
---@param y number
---@return boolean
function SetCursorLocation(x, y) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE10198D5)  
---Sets the on-screen drawing origin for draw-functions in world coordinates.
---
---The effect can be reset by calling [`CLEAR_DRAW_ORIGIN`](#\_0xDD76B263) and is limited to 32 different origins each frame.
---@param x number
---@param y number
---@param z number
---@param is2d boolean
function SetDrawOrigin(x, y, z, is2d) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x85A10FFD)  
---Sets whether or not ownership checks should be performed while trying to stow a carriable on a hunting wagon.
---@param ignore boolean
function SetIgnoreVehicleOwnershipForStowing(ignore) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5FB53015)  
---Possible Types:
---
---```
---0 = Off,
---1 = Regular,
---2 = Expanded,
---3 = Simple,
---```
---@param type integer
function SetMinimapType(type) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xADA9255D)  
---Sets the text font for the current text drawing command.
---@param fontId integer
function SetTextFontForCurrentCommand(fontId) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x68CDFA60)  
---This native does not have an official description.
---@param justifyType integer
function SetTextJustification(justifyType) end

---**`CFX` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6F60AB54)  
---This native does not have an official description.
---@param start number
---@param end_ number
function SetTextWrap(start, end_) end
