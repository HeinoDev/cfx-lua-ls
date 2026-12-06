---@meta

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xEF01D36B9C9D0C7B)  
---Does stuff like this:\
---gyazo.com/7fcb78ea3520e3dbc5b2c0c0f3712617\
---Example:\
---int GetHash = GET_HASH_KEY("fe_menu_version_corona_lobby");\
---ACTIVATE_FRONTEND_MENU(GetHash, 0, -1);\
---BOOL p1 is a toggle to define the game in pause.\
---int p2 is unknown but -1 always works, not sure why though.\
---\[30/03/2017] ins1de :\
---the int p2 is actually a component variable. When the pause menu is visible, it opens the tab related to it.\
---Example : Function.Call(Hash.ACTIVATE_FRONTEND_MENU,-1171018317, 0, 42);\
---Result : Opens the "Online" tab without pausing the menu, with -1 it opens the map.
---
---Below is a list of all known Frontend Menu Hashes.
---
---*   FE_MENU_VERSION_SP_PAUSE
---*   FE_MENU_VERSION_MP_PAUSE
---*   FE_MENU_VERSION_CREATOR_PAUSE
---*   FE_MENU_VERSION_CUTSCENE_PAUSE
---*   FE_MENU_VERSION_SAVEGAME
---*   FE_MENU_VERSION_PRE_LOBBY
---*   FE_MENU_VERSION_LOBBY
---*   FE_MENU_VERSION_MP_CHARACTER_SELECT
---*   FE_MENU_VERSION_MP_CHARACTER_CREATION
---*   FE_MENU_VERSION_EMPTY
---*   FE_MENU_VERSION_EMPTY_NO_BACKGROUND
---*   FE_MENU_VERSION_TEXT_SELECTION
---*   FE_MENU_VERSION_CORONA
---*   FE_MENU_VERSION_CORONA_LOBBY
---*   FE_MENU_VERSION_CORONA_JOINED_PLAYERS
---*   FE_MENU_VERSION_CORONA_INVITE_PLAYERS
---*   FE_MENU_VERSION_CORONA_INVITE_FRIENDS
---*   FE_MENU_VERSION_CORONA_INVITE_CREWS
---*   FE_MENU_VERSION_CORONA_INVITE_MATCHED_PLAYERS
---*   FE_MENU_VERSION_CORONA_INVITE_LAST_JOB_PLAYERS
---*   FE_MENU_VERSION_CORONA_RACE
---*   FE_MENU_VERSION_CORONA_BETTING
---*   FE_MENU_VERSION_JOINING_SCREEN
---*   FE_MENU_VERSION_LANDING_MENU
---*   FE_MENU_VERSION_LANDING_KEYMAPPING_MENU
---@param menuhash integer | string
---@param togglePause boolean
---@param component integer
function ActivateFrontendMenu(menuhash, togglePause, component) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCE5D0E5E315DB238)  
---Adds a rectangular blip for the specified coordinates/area.
---
---It is recommended to use [SET_BLIP_ROTATION](#\_0xF87683CDF73C3F6E) and [SET_BLIP_COLOUR](#\_0x03D7FB09E75D6B7E) to make the blip not rotate along with the camera.
---
---By default, the blip will show as a *regular* blip with the specified color/sprite if it is outside of the minimap view.
---
---(Native name is *likely* to actually be ADD_BLIP_FOR_AREA, but due to the usual reasons this can't be confirmed)
---@param x number
---@param y number
---@param z number
---@param width number
---@param height number
---@return integer
function AddBlipForArea(x, y, z, width, height) end

---@deprecated
N_0xce5d0e5e315db238 = AddBlipForArea

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5A039BB0BCA604B6)  
---Creates a blip for the specified coordinates. You can use `SET_BLIP_` natives to change the blip.
---@param x number
---@param y number
---@param z number
---@return integer
function AddBlipForCoord(x, y, z) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5CDE92C702A8FCE7)  
---Create a blip that by default is red (enemy), you can use [SET_BLIP_AS_FRIENDLY](#\_0xC6F43D0E) to make it blue (friend).\
---Can be used for objects, vehicles and peds.
---
---Example of enemy:
---![enemy](https://i.imgur.com/LIizV6S.png)
---Example of friend:
---![friend](https://i.imgur.com/XrCuvZP.png)
---@param entity integer
---@return integer
function AddBlipForEntity(entity) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBE339365C863BD36)  
---This native does not have an official description.
---@param pickup integer
---@return integer
function AddBlipForPickup(pickup) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x46818D79B1F7499A)  
---Create a blip with a radius for the specified coordinates (it doesnt create the blip sprite, so you need to use [AddBlipCoords](#\_0xC6F43D0E))
---
---Example image:
---![example](https://i.imgur.com/fDCmHVD.png)
---@param posX number
---@param posY number
---@param posZ number
---@param radius number
---@return integer
function AddBlipForRadius(posX, posY, posZ, radius) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x60296AF4BA14ABC5)  
---This native does not have an official description.
---@param addToBrief boolean
function AddNextMessageToPreviousBriefs(addToBrief) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x311438A071DD9B1A)  
---This native does not have an official description.
---@param x number
---@param y number
---@param z number
function AddPointToGpsCustomRoute(x, y, z) end

---@deprecated
N_0x311438a071dd9b1a = AddPointToGpsCustomRoute

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA905192A6781C41B)  
---This native does not have an official description.
---@param x number
---@param y number
---@param z number
function AddPointToGpsMultiRoute(x, y, z) end

---@deprecated
N_0xa905192a6781c41b = AddPointToGpsMultiRoute

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE7DCB5B874BCD96E)  
---Adds a float to a text component placeholder, replacing `~1~` in the current text command's text label.
---
---![Example output](https://i.imgur.com/jvuQ0II.png)
---@param value number
---@param decimalPlaces integer
function AddTextComponentFloat(value, decimalPlaces) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0E4C749FF9DE9CC4)  
---This native does not have an official description.
---@param value integer
---@param commaSeparated boolean
function AddTextComponentFormattedInteger(value, commaSeparated) end

---@deprecated
N_0x0e4c749ff9de9cc4 = AddTextComponentFormattedInteger

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x03B504CF259931BC)  
---This native does not have an official description.
---@param value integer
function AddTextComponentInteger(value) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x80EAD8E2E1D5D52E)  
---This native does not have an official description.
---@param blip integer
function AddTextComponentSubstringBlipName(blip) end

---@deprecated
N_0x80ead8e2e1d5d52e = AddTextComponentSubstringBlipName

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5F68520888E69014)  
---Certain characters like `<` will have to be escaped using html entities (e.g. `&lt;`), otherwise the text wont display properly.
---@param string string
function AddTextComponentSubstringKeyboardDisplay(string) end

---@deprecated
AddTextComponentString3 = AddTextComponentSubstringKeyboardDisplay
---@deprecated
AddTextComponentScaleform = AddTextComponentSubstringKeyboardDisplay

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x761B77454205A61D)  
---```
---p1 was always -1
---```
---@param p0 string
---@param p1 integer
function AddTextComponentSubstringPhoneNumber(p0, p1) end

---@deprecated
N_0x761b77454205a61d = AddTextComponentSubstringPhoneNumber
---@deprecated
AddTextComponentAppTitle = AddTextComponentSubstringPhoneNumber

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6C188BE134E074AA)  
---Adds an arbitrary string as a text component placeholder, replacing `~a~` in the current text command's text label.
---
---See the documentation on text formatting for more information.
---@param text string
function AddTextComponentSubstringPlayerName(text) end

---@deprecated
AddTextComponentString = AddTextComponentSubstringPlayerName

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC63CD5D2920ACBE7)  
---This native does not have an official description.
---@param labelName string
function AddTextComponentSubstringTextLabel(labelName) end

---@deprecated
AddTextComponentItemString = AddTextComponentSubstringTextLabel

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x17299B63C7683A2B)  
---```
---It adds the localized text of the specified GXT entry name. Eg. if the argument is GET_HASH_KEY("ES_HELP"), adds "Continue". Just uses a text labels hash key  
---```
---@param gxtEntryHash integer | string
function AddTextComponentSubstringTextLabelHashKey(gxtEntryHash) end

---@deprecated
N_0x17299b63c7683a2b = AddTextComponentSubstringTextLabelHashKey

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1115F16B8AB9E8BF)  
---Takes a time in milliseconds and converts it to a string. Use `~a~` to mark the position in your line of text where you want this substring inserted.
---
---```cpp
---enum eTimeFormat {
---    TEXT_FORMAT_MILLISECONDS = 1,
---    TEXT_FORMAT_SECONDS = 2,
---    TEXT_FORMAT_MINUTES = 4,
---    TEXT_FORMAT_HOURS = 8,
---    TEXT_FORMAT_DAYS = 16,
---    // e.g. show 12:20 not 00:12:20
---    TEXT_FORMAT_HIDE_LEADING_UNITS_EQUAL_TO_ZERO = 32,
---    // e.g. show 1:14 not 01:14
---    TEXT_FORMAT_HIDE_LEADING_ZEROS_ON_LEADING_UNITS = 64,
---    // e.g. show 3m24s not 3:24
---    TEXT_FORMAT_SHOW_UNIT_DIVIDERS_AS_LETTERS = 128,
---    // e.g. show 3m24 not 3m24s
---    TEXT_FORMAT_HIDE_UNIT_LETTER_FOR_SMALLEST_UNITS = 256,
---    // e.g. show 05:51 not 05:519
---    TEXT_FORMAT_HIDE_MILLISECONDS_UNITS_DIGIT = 512,
---    // e.g. show 05:5 not 05:519
---    TEXT_FORMAT_HIDE_MILLISECONDS_TENS_DIGIT = 1024,
---    // e.g. show 12.345 not 12:345
---    TEXT_FORMAT_USE_DOT_FOR_MILLISECOND_DIVIDER = 2048
---}
---```
---@param timestamp integer
---@param format integer
function AddTextComponentSubstringTime(timestamp, format) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x94CF4AC034C9C986)  
---```
---This native (along with 0x5F68520888E69014 and 0x6C188BE134E074AA) do not actually filter anything. They simply add the provided text (as of 944)  
---```
---@param website string
function AddTextComponentSubstringWebsite(website) end

---@deprecated
AddTextComponentString2 = AddTextComponentSubstringWebsite

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE67C6DFD386EA5E7)  
---Before:
---![](https://imgur.com/a/RF1JHOS)
---After:
---![](https://imgur.com/a/Z8LnHHc)
---@param allow boolean
function AllowDisplayOfMultiplayerCashText(allow) end

---@deprecated
N_0xe67c6dfd386ea5e7 = AllowDisplayOfMultiplayerCashText

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCC3FDDED67BCFC63)  
---Allows opening the pause menu this frame, when the player is dead.
function AllowPauseMenuWhenDeadThisFrame() end

---@deprecated
N_0xcc3fdded67bcfc63 = AllowPauseMenuWhenDeadThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x60734CC207C9833C)  
---This native does not have an official description.
---@param toggle boolean
function AllowSonarBlips(toggle) end

---@deprecated
N_0x60734cc207c9833c = AllowSonarBlips

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xABA17D7CE615ADBF)  
---```
---Initializes the text entry for the the text next to a loading prompt. All natives for for building UI texts can be used here  
---BEGIN_TEXT_COMMAND_PRINT  
---e.g  
---void StartLoadingMessage(char *text, int spinnerType = 3)  
---	{  
---_SET_LOADING_PROMPT_TEXT_ENTRY("STRING");  
---ADD_TEXT_COMPONENT_SUBSTRING_PLAYER_NAME(text);  
---_SHOW_LOADING_PROMPT(spinnerType);  
---	}  
---/*OR*/  
---	void ShowLoadingMessage(char *text, int spinnerType = 3, int timeMs = 10000)  
---	{  
---_SET_LOADING_PROMPT_TEXT_ENTRY("STRING");  
---ADD_TEXT_COMPONENT_SUBSTRING_PLAYER_NAME(text);  
---_SHOW_LOADING_PROMPT(spinnerType);  
---WAIT(timeMs);  
---_REMOVE_LOADING_PROMPT();  
---	}  
---These are some localized strings used in the loading spinner.  
---"PM_WAIT"                   = Please Wait  
---"CELEB_WPLYRS"              = Waiting For Players.  
---"CELL_SPINNER2"             = Scanning storage.  
---"ERROR_CHECKYACHTNAME" = Registering your yacht's name. Please wait.  
---"ERROR_CHECKPROFANITY"   = Checking your text for profanity. Please wait.  
---"FM_COR_AUTOD"                        = Just spinner no text  
---"FM_IHELP_WAT2"                        = Waiting for other players  
---"FM_JIP_WAITO"                            = Game options are being set  
---"FMMC_DOWNLOAD"                    = Downloading  
---"FMMC_PLYLOAD"                         = Loading  
---"FMMC_STARTTRAN"                    = Launching session  
---"HUD_QUITTING"                           =  Quiting session  
---"KILL_STRIP_IDM"                         = Waiting for to accept  
---"MP_SPINLOADING"                      = Loading  
---```
---@param string string
function BeginTextCommandBusyspinnerOn(string) end

---@deprecated
N_0xaba17d7ce615adbf = BeginTextCommandBusyspinnerOn
---@deprecated
SetLoadingPromptTextEntry = BeginTextCommandBusyspinnerOn
---@deprecated
BeginTextCommandBusyString = BeginTextCommandBusyspinnerOn

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE124FA80A759019C)  
---```
---clears a print text command with this text  
---```
---@param text string
function BeginTextCommandClearPrint(text) end

---@deprecated
N_0xe124fa80a759019c = BeginTextCommandClearPrint

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8509B634FBE7DA11)  
---```
---Used to be known as _SET_TEXT_COMPONENT_FORMAT  
---```
---@param inputType string
function BeginTextCommandDisplayHelp(inputType) end

---@deprecated
SetTextComponentFormat = BeginTextCommandDisplayHelp

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x25FBB336DF1804CB)  
---```
---The following were found in the decompiled script files:  
---STRING, TWOSTRINGS, NUMBER, PERCENTAGE, FO_TWO_NUM, ESMINDOLLA, ESDOLLA, MTPHPER_XPNO, AHD_DIST, CMOD_STAT_0, CMOD_STAT_1, CMOD_STAT_2, CMOD_STAT_3, DFLT_MNU_OPT, F3A_TRAFDEST, ES_HELP_SOC3  
---ESDOLLA   
---ESMINDOLLA - cash (negative)  
---Used to be known as _SET_TEXT_ENTRY  
---```
---@param text string
function BeginTextCommandDisplayText(text) end

---@deprecated
SetTextEntry = BeginTextCommandDisplayText

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x54CE8AC98E120CAB)  
---```
---BEGIN_TEXT_COMMAND_*
---Example:
---_BEGIN_TEXT_COMMAND_GET_WIDTH("NUMBER");
---ADD_TEXT_COMPONENT_FLOAT(69.420f, 2);
---float width = _END_TEXT_COMMAND_GET_WIDTH(1);
---```
---@param text string
function BeginTextCommandGetWidth(text) end

---@deprecated
SetTextEntryForWidth = BeginTextCommandGetWidth
---@deprecated
BeginTextCommandWidth = BeginTextCommandGetWidth

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x853648FD1063A213)  
---```
---nothin doin.   
---BOOL Message(char* text)  
---	{  
---BEGIN_TEXT_COMMAND_IS_MESSAGE_DISPLAYED("STRING");  
---ADD_TEXT_COMPONENT_SUBSTRING_PLAYER_NAME(text);  
---return END_TEXT_COMMAND_IS_MESSAGE_DISPLAYED();  
---	}  
---```
---@param text string
function BeginTextCommandIsMessageDisplayed(text) end

---@deprecated
N_0x853648fd1063a213 = BeginTextCommandIsMessageDisplayed

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0A24DA3A41B718F5)  
---This native does not have an official description.
---@param labelName string
function BeginTextCommandIsThisHelpMessageBeingDisplayed(labelName) end

---@deprecated
N_0x0a24da3a41b718f5 = BeginTextCommandIsThisHelpMessageBeingDisplayed

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x521FB041D93DD0E4)  
---```
---get's line count  
---int GetLineCount(char *text, float x, float y)  
---	{  
---_BEGIN_TEXT_COMMAND_LINE_COUNT("STRING");  
---                ADD_TEXT_COMPONENT_SUBSTRING_PLAYER_NAME(text);  
---return _END_TEXT_COMMAND_GET_LINE_COUNT(x, y);  
---	}  
---```
---@param entry string
function BeginTextCommandLineCount(entry) end

---@deprecated
SetTextGxtEntry = BeginTextCommandLineCount

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x23D69E0465570028)  
---This native does not have an official description.
---@param p0 string
function BeginTextCommandObjective(p0) end

---@deprecated
N_0x23d69e0465570028 = BeginTextCommandObjective

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8F9EE5687F8EECCD)  
---This native does not have an official description.
---@param gxtEntry string
function BeginTextCommandOverrideButtonText(gxtEntry) end

---@deprecated
N_0x8f9ee5687f8eeccd = BeginTextCommandOverrideButtonText
---@deprecated
BeginTextCommandTimer = BeginTextCommandOverrideButtonText

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB87A37EEB7FAA67D)  
---```
---Used to be known as _SET_TEXT_ENTRY_2  
---void ShowSubtitle(char *text)  
---{  
---	BEGIN_TEXT_COMMAND_PRINT("STRING");  
---	ADD_TEXT_COMPONENT_SUBSTRING_PLAYER_NAME(text);  
---	END_TEXT_COMMAND_PRINT(2000, 1);  
---}  
---```
---@param GxtEntry string
function BeginTextCommandPrint(GxtEntry) end

---@deprecated
SetTextEntry_2 = BeginTextCommandPrint

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF9113A30DE5C6670)  
---Starts a text command to change the name of a blip displayed in the pause menu.
---
---This should be paired with [`END_TEXT_COMMAND_SET_BLIP_NAME`](#\_0xBC38B49BCB83BC9B), once adding all required text components.
---@param textLabel string
function BeginTextCommandSetBlipName(textLabel) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x202709F4C58A0424)  
---Declares the entry type of a notification, for example "STRING".
---int ShowNotification(char \*text)
---{
---BEGIN_TEXT_COMMAND_THEFEED_POST("STRING");
---ADD_TEXT_COMPONENT_SUBSTRING_PLAYER_NAME(text);
---return \_DRAW_NOTIFICATION(1, 1);
---}
---@param text string
function BeginTextCommandThefeedPost(text) end

---@deprecated
SetNotificationTextEntry = BeginTextCommandThefeedPost

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB2A592B04648A9CB)  
---This native does not have an official description.
---@return boolean
function BusyspinnerIsDisplaying() end

---@deprecated
N_0xb2a592b04648a9cb = BusyspinnerIsDisplaying

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD422FCC5F239A915)  
---This native does not have an official description.
---@return boolean
function BusyspinnerIsOn() end

---@deprecated
N_0xd422fcc5f239a915 = BusyspinnerIsOn
---@deprecated
IsLoadingPromptBeingDisplayed = BusyspinnerIsOn

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x10D373323E5B9C0D)  
---```
---Removes the loading prompt at the bottom right of the screen.
---```
function BusyspinnerOff() end

---@deprecated
N_0x10d373323e5b9c0d = BusyspinnerOff
---@deprecated
RemoveLoadingPrompt = BusyspinnerOff

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0772DF77852C2E30)  
---```
---Displays cash change notifications on HUD.  
---```
---@param cash integer
---@param bank integer
function ChangeFakeMpCash(cash, bank) end

---@deprecated
SetSingleplayerHudCash = ChangeFakeMpCash
---@deprecated
SetPlayerCashChange = ChangeFakeMpCash

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2A179DF17CCF04CD)  
---This native does not have an official description.
---@param p0 integer
---@param p1 boolean
function ClearAdditionalText(p0, p1) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD12882D3FF82BF11)  
---Clears all active blip routes that have been set with [`SetBlipRoute`](#\_0x4F7D8A9BFB0B43E9).
function ClearAllBlipRoutes() end

---@deprecated
N_0xd12882d3ff82bf11 = ClearAllBlipRoutes

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6178F68A87A4D3A0)  
---This native does not have an official description.
function ClearAllHelpMessages() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9D292F73ADBD9313)  
---This native does not have an official description.
function ClearBrief() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7792424AA0EAC32E)  
---This native does not have an official description.
function ClearDynamicPauseMenuErrorMessage() end

---@deprecated
N_0x7792424aa0eac32e = ClearDynamicPauseMenuErrorMessage

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x50085246ABD3FEFA)  
---This native does not have an official description.
---@param hudIndex integer
---@param p1 boolean
function ClearFloatingHelp(hudIndex, p1) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE6DE0561D9232A64)  
---This native does not have an official description.
function ClearGpsCustomRoute() end

---@deprecated
N_0xe6de0561d9232a64 = ClearGpsCustomRoute

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x21986729D6A3A830)  
---```
---Clears the GPS flags. Only the script that originally called SET_GPS_FLAGS can clear them.  
---Doesn't seem like the flags are actually read by the game at all.  
---```
function ClearGpsFlags() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x67EEDEA1B9BAFD94)  
---Does the same as [`SET_GPS_MULTI_ROUTE_RENDER(false)`](#\_0x3DDA37128DD1ACA8)
function ClearGpsMultiRoute() end

---@deprecated
N_0x67eedea1b9bafd94 = ClearGpsMultiRoute

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xFF4FB7C8CDFA3DA7)  
---This native does not have an official description.
function ClearGpsPlayerWaypoint() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7AA5B4CE533C858B)  
---```
---Does the same as SET_RACE_TRACK_RENDER(false);
---```
function ClearGpsRaceTrack() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8DFCED7A656F8802)  
---This native does not have an official description.
---@param toggle boolean
function ClearHelp(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5E62BE5DC58E9E06)  
---This native does not have an official description.
function ClearPedInPauseMenu() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCC33FA791322B9D9)  
---This native does not have an official description.
function ClearPrints() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2708FC083123F9FF)  
---This native does not have an official description.
function ClearRaceGalleryBlips() end

---@deprecated
N_0x2708fc083123f9ff = ClearRaceGalleryBlips

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB57D8DD645CFA2CF)  
---**This native does absolutely nothing, just a nullsub**
function ClearReminderMessage() end

---@deprecated
N_0xb57d8dd645cfa2cf = ClearReminderMessage

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2CEA2839313C09AC)  
---This native does not have an official description.
function ClearSmallPrints() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCF708001E1E536DD)  
---```
---p0: found arguments in the b617d scripts: pastebin.com/X5akCN7z  
---```
---@param p0 string
function ClearThisPrint(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1AC8F4AD40E22127)  
---This native does not have an official description.
function CloseMultiplayerChat() end

---@deprecated
AbortTextChat = CloseMultiplayerChat

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD2B32BE3FC1626C6)  
---This native does not have an official description.
function CloseSocialClubMenu() end

---@deprecated
N_0xd2b32be3fc1626c6 = CloseSocialClubMenu

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBFEFE3321A3F5015)  
---As per the name, this native creates a "fake" gamer tag that is attached to a specific ped.
---Unlike "real" gamer tags, you cannot set the crew colour of these gamer tags.
---
---To create gamer tags for actual players and for more gamer tag information, see [CREATE_MP_GAMER_TAG_WITH_CREW_COLOR](#\_0x6DD05E9D83EFA4C9).
---@param ped integer
---@param username string
---@param crewIsPrivate boolean
---@param crewIsRockstar boolean
---@param crewName string
---@param crewRank integer
---@return integer
function CreateFakeMpGamerTag(ped, username, crewIsPrivate, crewIsRockstar, crewName, crewRank) end

---@deprecated
N_0xbfefe3321a3f5015 = CreateFakeMpGamerTag
---@deprecated
CreateMpGamerTag = CreateFakeMpGamerTag

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6DD05E9D83EFA4C9)  
---Creates a gamer tag for the specified local player ID, automatically attached to the player's current ped.
---The created gamer tag will have the same ID as the player. You can use [IS_MP_GAMER_TAG_ACTIVE](#\_0x4E929E7A5796FD26) to check if a gamer tag already exists for a player.
---After the gamer tag is created, all components will be set as invisible. Use [SET_MP_GAMER_TAG_VISIBILITY](#\_0x63BB75ABEDC1F6A0) to change the visibility of individual components or [\_SET_MP_GAMER_TAG_VISIBILITY_ALL](#\_0xEE76FF7E6A0166B0) to set all of them at once.
---
---To create a gamer tag for a ped that is not a player, see [CREATE_FAKE_MP_GAMER_TAG](#\_0xBFEFE3321A3F5015).
---@param player integer
---@param username string
---@param crewIsPrivate boolean
---@param crewIsRockstar boolean
---@param crewName string
---@param crewRank integer
---@param crewR integer
---@param crewG integer
---@param crewB integer
function CreateMpGamerTagWithCrewColor(player, username, crewIsPrivate, crewIsRockstar, crewName, crewRank, crewR, crewG, crewB) end

---@deprecated
N_0x6dd05e9d83efa4c9 = CreateMpGamerTagWithCrewColor
---@deprecated
CreateMpGamerTagColor = CreateMpGamerTagWithCrewColor
---@deprecated
SetMpGamerTagColor = CreateMpGamerTagWithCrewColor
---@deprecated
CreateMpGamerTagForNetPlayer = CreateMpGamerTagWithCrewColor

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD8E694757BCEA8E9)  
---Same as [`SET_WAYPOINT_OFF`](#\_0xA7E4E2D361C2627F), except it checks if the local player is the owner of the waypoint.
function DeleteWaypointsFromThisPlayer() end

---@deprecated
N_0xd8e694757bcea8e9 = DeleteWaypointsFromThisPlayer
---@deprecated
DeleteWaypoint = DeleteWaypointsFromThisPlayer

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6D3465A73092F0E6)  
---This native does not have an official description.
function DisableFrontendThisFrame() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1DB21A44B09E8BA3)  
---If true is passed, the player won't be able to open the multiplayer chat
---@param disable boolean
function DisableMultiplayerChat(disable) end

---@deprecated
SetTextChatUnk = DisableMultiplayerChat

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA5E78BA2B1331C55)  
---This native does not have an official description.
---@param display boolean
function DisplayAmmoThisFrame(display) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x276B6CE369C33678)  
---This native does not have an official description.
---@param toggle boolean
function DisplayAreaName(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x96DEC8D5430208B7)  
---```
---"DISPLAY_CASH(true);" makes the cash amount render on the screen when appropriate  
---"DISPLAY_CASH(false);" disables cash amount rendering  
---```
---@param display boolean
function DisplayCash(display) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x960C9FF8F616E41C)  
---Shows a help message for one frame.
---Do note that this message doesn't get added to the Pause Menu info section.
---@param pTextLabel string
---@param bCurvedWindow boolean
function DisplayHelpTextThisFrame(pTextLabel, bCurvedWindow) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA6294919E56FF02A)  
---```
---If Hud should be displayed  
---```
---@param toggle boolean
function DisplayHud(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7669F9E39DC17063)  
---Enables drawing some hud components, such as help labels, this frame, when the player is dead.
function DisplayHudWhenDeadThisFrame() end

---@deprecated
N_0x7669f9e39dc17063 = DisplayHudWhenDeadThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x402F9ED62087E898)  
---This native does not have an official description.
function DisplayHudWhenPausedThisFrame() end

---@deprecated
N_0x402f9ed62087e898 = DisplayHudWhenPausedThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x82CEDC33687E1F50)  
---Toggles whether or not name labels are shown on the expanded minimap next to player blips, like in GTA:O.
---Doesn't need to be called every frame.
---Make sure to call SET_BLIP_CATEGORY with index 7 for this to work on the desired blip.
---@param toggle boolean
function DisplayPlayerNameTagsOnBlips(toggle) end

---@deprecated
N_0x82cedc33687e1f50 = DisplayPlayerNameTagsOnBlips

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA0EBB943C300E693)  
---```
---If Minimap / Radar should be displayed.
---```
---@param toggle boolean
function DisplayRadar(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x73115226F4814E62)  
---```
---Displays the crosshair for this frame.  
---```
function DisplaySniperScopeThisFrame() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA6DB27D19ECBB7DA)  
---This native does not have an official description.
---@param blip integer
---@return boolean
function DoesBlipExist(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDD2238F57B977751)  
---This native does not have an official description.
---@param blip integer
---@return boolean
function DoesBlipHaveGpsRoute(blip) end

---@deprecated
N_0xdd2238f57b977751 = DoesBlipHaveGpsRoute

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x15B8ECF844EE67ED)  
---```
---Returns whether the ped's blip is controlled by the game.   
---It's the default blip you can see on enemies during freeroam in singleplayer (the one that fades out quickly).  
---```
---@param ped integer
---@return boolean
function DoesPedHaveAiBlip(ped) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1C7302E725259789)  
---This native does not have an official description.
---@param gxt string
---@return boolean
function DoesTextBlockExist(gxt) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xAC09CA973C564252)  
---```
---Checks if the passed gxt name exists in the game files.  
---```
---@param gxt string
---@return boolean
function DoesTextLabelExist(gxt) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6D14BFDC33B34F55)  
---```
---When calling this, the current frame will have the players "arrow icon" be focused on the dead center of the radar.
---```
function DontTiltMinimapThisFrame() end

---@deprecated
CenterPlayerOnRadarThisFrame = DontTiltMinimapThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBF4F34A85CA2970C)  
---Allows HUD to be drawn over screen fade every frame this function is called.
function DrawHudOverFadeThisFrame() end

---@deprecated
N_0xbf4f34a85ca2970c = DrawHudOverFadeThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBD12F8228410D9B4)  
---```cpp
---enum eBusySpinnerType
---{
---	BUSY_SPINNER_LEFT = 0,
---	BUSY_SPINNER_LEFT_2 = 1,
---	BUSY_SPINNER_LEFT_3 = 2,
---	BUSY_SPINNER_SAVE = 3,
---	BUSY_SPINNER_RIGHT = 4,
---};
---```
---@param busySpinnerType integer
function EndTextCommandBusyspinnerOn(busySpinnerType) end

---@deprecated
N_0xbd12f8228410d9b4 = EndTextCommandBusyspinnerOn
---@deprecated
ShowLoadingPrompt = EndTextCommandBusyspinnerOn
---@deprecated
EndTextCommandBusyString = EndTextCommandBusyspinnerOn

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xFCC75460ABA29378)  
---This native does not have an official description.
function EndTextCommandClearPrint() end

---@deprecated
N_0xfcc75460aba29378 = EndTextCommandClearPrint

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x238FFE5C7B0498A6)  
---This native does not have an official description.
---@param shape integer
---@param loop boolean
---@param beep boolean
---@param duration integer
function EndTextCommandDisplayHelp(shape, loop, beep, duration) end

---@deprecated
DisplayHelpTextFromStringLabel = EndTextCommandDisplayHelp

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCD015E5BB0D96A57)  
---```
---After applying the properties to the text (See UI::SET_TEXT_), this will draw the text in the applied position. Also 0.0f < x, y < 1.0f, percentage of the axis.  
---```
---
---```
---NativeDB Added Parameter 3: int p2
---```
---@param x number
---@param y number
function EndTextCommandDisplayText(x, y) end

---@deprecated
DrawText = EndTextCommandDisplayText

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x85F061DA64ED2F67)  
---```
---END_TEXT_COMMAND_*
---In scripts font most of the time is passed as 1.
---Use _BEGIN_TEXT_GET_COMMAND_GET_WIDTH
---param is not font from what i've tested
---```
---@param p0 boolean
---@return number
function EndTextCommandGetWidth(p0) end

---@deprecated
GetTextScreenWidth = EndTextCommandGetWidth

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8A9BA1AB3E237613)  
---This native does not have an official description.
---@return boolean
function EndTextCommandIsMessageDisplayed() end

---@deprecated
N_0x8a9ba1ab3e237613 = EndTextCommandIsMessageDisplayed

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x10BDDBFC529428DD)  
---Returns whether a specific help message is being displayed or not.
---
---```cpp
---enum HudIndexes {
---    HELP_TEXT = 0,
---    FLOATING_HELP_TEXT_1 = 1,
---    FLOATING_HELP_TEXT_2 = 2,
---}
---```
---@param hudIndex integer
---@return boolean
function EndTextCommandIsThisHelpMessageBeingDisplayed(hudIndex) end

---@deprecated
N_0x10bddbfc529428dd = EndTextCommandIsThisHelpMessageBeingDisplayed

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9040DFB09BE75706)  
---```
---END_TEXT_COMMAND_*
---Determines how many lines the text string will use when drawn on screen.
---Must use 0x521FB041D93DD0E4 for setting up
---```
---@param x number
---@param y number
---@return integer
function EndTextCommandLineCount(x, y) end

---@deprecated
N_0x9040dfb09be75706 = EndTextCommandLineCount
---@deprecated
GetTextScreenLineCount = EndTextCommandLineCount
---@deprecated
EndTextCommandGetLineCount = EndTextCommandLineCount

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCFDBDF5AE59BA0F4)  
---This native does not have an official description.
---@param p0 boolean
function EndTextCommandObjective(p0) end

---@deprecated
N_0xcfdbdf5ae59ba0f4 = EndTextCommandObjective

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA86911979638106F)  
---This native does not have an official description.
---@param buttonIndex integer
function EndTextCommandOverrideButtonText(buttonIndex) end

---@deprecated
N_0xa86911979638106f = EndTextCommandOverrideButtonText
---@deprecated
EndTextCommandTimer = EndTextCommandOverrideButtonText

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9D77056A530643F6)  
---```
---Draws the subtitle at middle center of the screen.  
---int duration = time in milliseconds to show text on screen before disappearing  
---drawImmediately = If true, the text will be drawn immediately, if false, the text will be drawn after the previous subtitle has finished  
---Used to be known as _DRAW_SUBTITLE_TIMED  
---```
---@param duration integer
---@param drawImmediately boolean
function EndTextCommandPrint(duration, drawImmediately) end

---@deprecated
DrawSubtitleTimed = EndTextCommandPrint

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBC38B49BCB83BC9B)  
---Finalizes a text command started with [`BEGIN_TEXT_COMMAND_SET_BLIP_NAME`](#\_0xF9113A30DE5C6670), setting the name
---of the specified blip.
---@param blip integer
function EndTextCommandSetBlipName(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xAA295B6F28BD587D)  
---Shows an "award" notification above the minimap, lua example result:
---
---![](https://i.imgur.com/9U2x4ek.png)
---
---Old description:
---
---```
---Example:  
---UI::_SET_NOTIFICATION_TEXT_ENTRY("HUNT");  
---UI::_0xAA295B6F28BD587D("Hunting", "Hunting_Gold_128", 0, 109, "HUD_MED_UNLKED");  
---```
---@param textureDict string
---@param textureName string
---@param rpBonus integer
---@param colorOverlay integer
---@param titleLabel string
---@return integer
function EndTextCommandThefeedPostAward(textureDict, textureName, rpBonus, colorOverlay, titleLabel) end

---@deprecated
N_0xaa295b6f28bd587d = EndTextCommandThefeedPostAward
---@deprecated
DrawNotificationIcon = EndTextCommandThefeedPostAward
---@deprecated
DrawNotificationAward = EndTextCommandThefeedPostAward

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8EFCCF6EC66D85E4)  
---This native does not have an official description.
---@param chTitle string
---@param clanTxd string
---@param clanTxn string
---@param isImportant boolean
---@param showSubtitle boolean
---@return integer
function EndTextCommandThefeedPostCrewRankup(chTitle, clanTxd, clanTxn, isImportant, showSubtitle) end

---@deprecated
N_0x8efccf6ec66d85e4 = EndTextCommandThefeedPostCrewRankup

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x97C9E4E7024A8F2C)  
---```
---This function and the one below it are for after you receive an invite, not sending it.  
---p0 = 1 or 0  
---nothin doin.   
---int invite(Player player)  
---	{  
---int iVar2, iVar3;  
---networkHandleMgr handle;  
---NETWORK_HANDLE_FROM_PLAYER(player, &handle.netHandle, 13);  
---networkClanMgr clan;  
---char *playerName = GET_PLAYER_NAME(player);  
---_SET_NOTIFICATION_TEXT_ENTRY("STRING");  
---_SET_NOTIFACTION_COLOR_NEXT(0);  
---ADD_TEXT_COMPONENT_SUBSTRING_PLAYER_NAME(playerName);  
---if (NETWORK_CLAN_PLAYER_GET_DESC(&clan, 35, &handle.netHandle))  
---{  
---	iVar2 = 0;  
---	if (ARE_STRINGS_EQUAL(clan.unk22, "Leader") && clan.unk30 == 0)  
---	{  
---iVar2 = 1;  
---	}  
---	if (clan.unk21 > 0)  
---	{  
---iVar3 = 0;  
---	}  
---	else  
---	{  
---iVar3 = 1;  
---	}  
---	BOOL unused = _0x54E79E9C(&clan.clanHandle, 35);  
---	return _DRAW_NOTIFICATION_APARTMENT_INVITE(iVar3, 0 /*unused*/, &clan.unk17, clan.unk30, iVar2, 0, clan.clanHandle, 0, 0, 0);  
---}  
---	}  
---```
---@param crewTypeIsPrivate boolean
---@param crewTagContainsRockstar boolean
---@param rank integer
---@param hasFounderStatus boolean
---@param isImportant boolean
---@param clanHandle integer
---@param r integer
---@param g integer
---@param b integer
---@return integer, integer
function EndTextCommandThefeedPostCrewtag(crewTypeIsPrivate, crewTagContainsRockstar, rank, hasFounderStatus, isImportant, clanHandle, r, g, b) end

---@deprecated
N_0x97c9e4e7024a8f2c = EndTextCommandThefeedPostCrewtag
---@deprecated
NotificationSendApartmentInvite = EndTextCommandThefeedPostCrewtag
---@deprecated
DrawNotificationApartmentInvite = EndTextCommandThefeedPostCrewtag

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x137BC35589E34E1E)  
---```
---p0 = 1 or 0  
---crashes my game...  
---this is for sending invites to network players - jobs/apartment/ect...   
---return notification handle  
---int invite(Player player)  
---	{  
---networkHandleMgr netHandle;  
---networkClanMgr clan;  
---char *playerName = GET_PLAYER_NAME(player);  
---_SET_NOTIFICATION_TEXT_ENTRY("STRING");  
---_SET_NOTIFACTION_COLOR_NEXT(1);  
---ADD_TEXT_COMPONENT_SUBSTRING_PLAYER_NAME(playerName);  
---NETWORK_HANDLE_FROM_PLAYER(player, &netHandle.netHandle, 13);  
---if (NETWORK_CLAN_PLAYER_IS_ACTIVE(&netHandle.netHandle))  
---{  
---	NETWORK_CLAN_PLAYER_GET_DESC(&clan.clanHandle, 35, &netHandle.netHandle);  
---	_DRAW_NOTIFICATION_CLAN_INVITE(0, _0x54E79E9C(&clan.clanHandle, 35), &clan.unk17, clan.isLeader, 0, 0, clan.clanHandle, playerName, 0, 0, 0);  
---}  
---	}  
---```
---@param crewTypeIsPrivate boolean
---@param crewTagContainsRockstar boolean
---@param rank integer
---@param isLeader boolean
---@param isImportant boolean
---@param clanHandle integer
---@param gamerStr string
---@param r integer
---@param g integer
---@param b integer
---@return integer, integer
function EndTextCommandThefeedPostCrewtagWithGameName(crewTypeIsPrivate, crewTagContainsRockstar, rank, isLeader, isImportant, clanHandle, gamerStr, r, g, b) end

---@deprecated
N_0x137bc35589e34e1e = EndTextCommandThefeedPostCrewtagWithGameName
---@deprecated
NotificationSendClanInvite = EndTextCommandThefeedPostCrewtagWithGameName
---@deprecated
DrawNotificationClanInvite = EndTextCommandThefeedPostCrewtagWithGameName

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1CCD9A37359072CF)  
---Sets some extra options for a notification. It adds an image (or icon type) and sets a notification title (sender) and subtitle (subject).
---
---Texture dictionary and texture name parameters are usually the same exact value.
---
---Example result:
---
---![](https://i.imgur.com/c2P5KBn.png)
---
---Old description with list of possible icons and texture names:
---
---```
---List of picNames: pastebin.com/XdpJVbHz  
---flash is a bool for fading in.  
---iconTypes:  
---1 : Chat Box  
---2 : Email  
---3 : Add Friend Request  
---4 : Nothing  
---5 : Nothing  
---6 : Nothing  
---7 : Right Jumping Arrow  
---8 : RP Icon  
---9 : $ Icon  
---"sender" is the very top header. This can be any old string.  
---"subject" is the header under the sender.  
---```
---@param textureDict string
---@param textureName string
---@param flash boolean
---@param iconType integer
---@param sender string
---@param subject string
---@return integer
function EndTextCommandThefeedPostMessagetext(textureDict, textureName, flash, iconType, sender, subject) end

---@deprecated
SetNotificationMessage = EndTextCommandThefeedPostMessagetext

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC6F580E4C94926AC)  
---This function can show pictures of every texture that can be requested by REQUEST_STREAMED_TEXTURE_DICT.
---Needs more research.
---Only one type of usage in the scripts:
---HUD::\_C6F580E4C94926AC("CHAR_ACTING_UP", "CHAR_ACTING_UP", 0, 0, "DI_FEED_CHAR", a\_0);
---@param txdName string
---@param textureName string
---@param flash boolean
---@param iconType integer
---@param sender string
---@param subject string
---@return integer
function EndTextCommandThefeedPostMessagetextGxtEntry(txdName, textureName, flash, iconType, sender, subject) end

---@deprecated
N_0xc6f580e4c94926ac = EndTextCommandThefeedPostMessagetextGxtEntry
---@deprecated
SetNotificationMessage_3 = EndTextCommandThefeedPostMessagetextGxtEntry
---@deprecated
EndTextCommandThefeedPostMessagetextEntry = EndTextCommandThefeedPostMessagetextGxtEntry

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1E6611149DB3DB6B)  
---Example, only occurrence in the scripts:
---
---```
---v_8 = UI::END_TEXT_COMMAND_THEFEED_POST_MESSAGETEXT_TU("CHAR_SOCIAL_CLUB", "CHAR_SOCIAL_CLUB", 0, 0, &v_9, "", a_5);
---```
---
---Example result:
---
---![](https://i.imgur.com/Qrf486G.png)
---@param picTxd string
---@param picTxn string
---@param flash boolean
---@param iconType integer
---@param nameStr string
---@param subtitleStr string
---@param durationMultiplier number
---@return integer
function EndTextCommandThefeedPostMessagetextTu(picTxd, picTxn, flash, iconType, nameStr, subtitleStr, durationMultiplier) end

---@deprecated
N_0x1e6611149db3db6b = EndTextCommandThefeedPostMessagetextTu
---@deprecated
SetNotificationMessage_4 = EndTextCommandThefeedPostMessagetextTu

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5CBF7BADE20DB93E)  
---```
---List of picNames pastebin.com/XdpJVbHz  
---flash is a bool for fading in.  
---iconTypes:  
---1 : Chat Box  
---2 : Email  
---3 : Add Friend Request  
---4 : Nothing  
---5 : Nothing  
---6 : Nothing  
---7 : Right Jumping Arrow  
---8 : RP Icon  
---9 : $ Icon  
---"sender" is the very top header. This can be any old string.  
---"subject" is the header under the sender.  
---"duration" is a multiplier, so 1.0 is normal, 2.0 is twice as long (very slow), and 0.5 is half as long.  
---"clanTag" shows a crew tag in the "sender" header, after the text. You need to use 3 underscores as padding. Maximum length of this field seems to be 7. (e.g. "MK" becomes "___MK", "ACE" becomes "___ACE", etc.)  
---```
---@param picTxd string
---@param picTxn string
---@param flash boolean
---@param iconType integer
---@param nameStr string
---@param subtitleStr string
---@param duration number
---@param crewPackedStr string
---@return integer
function EndTextCommandThefeedPostMessagetextWithCrewTag(picTxd, picTxn, flash, iconType, nameStr, subtitleStr, duration, crewPackedStr) end

---@deprecated
SetNotificationMessageClanTag = EndTextCommandThefeedPostMessagetextWithCrewTag

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x531B84E7DA981FB6)  
---```
---List of picNames: pastebin.com/XdpJVbHz  
---flash is a bool for fading in.  
---iconTypes:  
---1 : Chat Box  
---2 : Email  
---3 : Add Friend Request  
---4 : Nothing  
---5 : Nothing  
---6 : Nothing  
---7 : Right Jumping Arrow  
---8 : RP Icon  
---9 : $ Icon  
---"sender" is the very top header. This can be any old string.  
---"subject" is the header under the sender.  
---"duration" is a multiplier, so 1.0 is normal, 2.0 is twice as long (very slow), and 0.5 is half as long.  
---"clanTag" shows a crew tag in the "sender" header, after the text. You need to use 3 underscores as padding. Maximum length of this field seems to be 7. (e.g. "MK" becomes "___MK", "ACE" becomes "___ACE", etc.)  
---iconType2 is a mirror of iconType. It shows in the "subject" line, right under the original iconType.  
---int IconNotification(char *text, char *text2, char *Subject)  
---{  
---	_SET_NOTIFICATION_TEXT_ENTRY("STRING");  
---	ADD_TEXT_COMPONENT_SUBSTRING_PLAYER_NAME(text);  
---	_SET_NOTIFICATION_MESSAGE_CLAN_TAG_2("CHAR_SOCIAL_CLUB", "CHAR_SOCIAL_CLUB", 1, 7, text2, Subject, 1.0f, "__EXAMPLE", 7);  
---	return _DRAW_NOTIFICATION(1, 1);  
---}  
---```
---@param picTxd string
---@param picTxn string
---@param flash boolean
---@param iconType1 integer
---@param nameStr string
---@param subtitleStr string
---@param duration number
---@param crewPackedStr string
---@param iconType2 integer
---@param textColor integer
---@return integer
function EndTextCommandThefeedPostMessagetextWithCrewTagAndAdditionalIcon(picTxd, picTxn, flash, iconType1, nameStr, subtitleStr, duration, crewPackedStr, iconType2, textColor) end

---@deprecated
SetNotificationMessageClanTag_2 = EndTextCommandThefeedPostMessagetextWithCrewTagAndAdditionalIcon

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF020C96915705B3A)  
---Exactly the same as [`END_TEXT_COMMAND_THEFEED_POST_TICKER`](#\_0x2ED7843F8F801023).
---@param isImportant boolean
---@param showInBrief boolean
---@return integer
function EndTextCommandThefeedPostMpticker(isImportant, showInBrief) end

---@deprecated
DrawNotification_4 = EndTextCommandThefeedPostMpticker

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD202B92CBF1D816F)  
---```
---returns a notification handle, prints out a notification like below:  
---type range: 0   
---if you set type to 1, image goes from 0 - 39 - Xbox you can add text to  
---example:   
---UI::_0xD202B92CBF1D816F(1, 20, "Who you trynna get crazy with, ese? Don't you know I'm LOCO?!");  
---```
---@param eType integer
---@param iIcon integer
---@param sTitle string
---@return integer
function EndTextCommandThefeedPostReplayIcon(eType, iIcon, sTitle) end

---@deprecated
N_0xd202b92cbf1d816f = EndTextCommandThefeedPostReplayIcon
---@deprecated
DrawNotificationWithIcon = EndTextCommandThefeedPostReplayIcon

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDD6CB2CCE7C2735C)  
---```
---returns a notification handle, prints out a notification like below:
---type range: 0 - 2
---if you set type to 1, button accepts "~INPUT_SOMETHING~"
---example:
---HUD::_0xDD6CB2CCE7C2735C(1, "~INPUT_TALK~", "Who you trynna get crazy with, ese? Don't you know I'm LOCO?!");
---Examples from the scripts:
---l_D1[1/*1*/]=HUD::_DD6CB2CCE7C2735C(1,"~INPUT_REPLAY_START_STOP_RECORDING~","");
---l_D1[2/*1*/]=HUD::_DD6CB2CCE7C2735C(1,"~INPUT_SAVE_REPLAY_CLIP~","");
---l_D1[1/*1*/]=HUD::_DD6CB2CCE7C2735C(1,"~INPUT_REPLAY_START_STOP_RECORDING~","");
---l_D1[2/*1*/]=HUD::_DD6CB2CCE7C2735C(1,"~INPUT_REPLAY_START_STOP_RECORDING_SECONDARY~","");
---```
---
---Preview:
---![](https://i.imgur.com/gw6kWOe.jpeg)
---@param type integer
---@param button string
---@param text string
---@return integer
function EndTextCommandThefeedPostReplayInput(type, button, text) end

---@deprecated
N_0xdd6cb2cce7c2735c = EndTextCommandThefeedPostReplayInput
---@deprecated
DrawNotificationWithButton = EndTextCommandThefeedPostReplayInput

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2B7E9A4EAAA93C89)  
---[List of picture names](https://pastebin.com/XdpJVbHz)
---
---Example result:
---
---![](https://i.imgur.com/eyXFAyN.png)
---@param statTitle string
---@param iconEnum integer
---@param stepVal boolean
---@param barValue integer
---@param isImportant boolean
---@param picTxd string
---@param picTxn string
---@return integer
function EndTextCommandThefeedPostStats(statTitle, iconEnum, stepVal, barValue, isImportant, picTxd, picTxn) end

---@deprecated
N_0x2b7e9a4eaaa93c89 = EndTextCommandThefeedPostStats
---@deprecated
SetNotificationMessage_2 = EndTextCommandThefeedPostStats

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2ED7843F8F801023)  
---Posts a generic feed notification:
---
---![](https://i.ibb.co/GkHcFvf/image.png)
---@param isImportant boolean
---@param showInBrief boolean
---@return integer
function EndTextCommandThefeedPostTicker(isImportant, showInBrief) end

---@deprecated
DrawNotification = EndTextCommandThefeedPostTicker

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x44FA03975424A0EE)  
---Posts an above minimap feed notification that is forced (Previous messages will be cleared).
---@param isImportant boolean
---@param showInBrief boolean
---@return integer
function EndTextCommandThefeedPostTickerForced(isImportant, showInBrief) end

---@deprecated
DrawNotification_2 = EndTextCommandThefeedPostTickerForced

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x378E809BF61EC840)  
---Posts an above minimap feed message with tokens support (blips, input keys, etc...)
---@param isImportant boolean
---@param showInBrief boolean
---@return integer
function EndTextCommandThefeedPostTickerWithTokens(isImportant, showInBrief) end

---@deprecated
DrawNotification_3 = EndTextCommandThefeedPostTickerWithTokens

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x33EE12743CCD6343)  
---This native does not have an official description.
---@param chTitle string
---@param iconType integer
---@param chSubtitle string
---@return any
function EndTextCommandThefeedPostUnlock(chTitle, iconType, chSubtitle) end

---@deprecated
N_0x33ee12743ccd6343 = EndTextCommandThefeedPostUnlock

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC8F3AAF93D0600BF)  
---This native does not have an official description.
---@param chTitle string
---@param iconType integer
---@param chSubtitle string
---@param isImportant boolean
---@return any
function EndTextCommandThefeedPostUnlockTu(chTitle, iconType, chSubtitle, isImportant) end

---@deprecated
N_0xc8f3aaf93d0600bf = EndTextCommandThefeedPostUnlockTu

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7AE0589093A2E088)  
---This native does not have an official description.
---@param chTitle string
---@param iconType integer
---@param chSubtitle string
---@param isImportant boolean
---@param titleColor integer
---@param p5 boolean
---@return any
function EndTextCommandThefeedPostUnlockTuWithColor(chTitle, iconType, chSubtitle, isImportant, titleColor, p5) end

---@deprecated
N_0x7ae0589093a2e088 = EndTextCommandThefeedPostUnlockTuWithColor

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB6871B0555B02996)  
---```
---NativeDB Added Parameter 7: int hudColorIndex1
---NativeDB Added Parameter 8: int hudColorIndex2
---```
---@param ch1TXD string
---@param ch1TXN string
---@param val1 integer
---@param ch2TXD string
---@param ch2TXN string
---@param val2 integer
---@return integer
function EndTextCommandThefeedPostVersusTu(ch1TXD, ch1TXN, val1, ch2TXD, ch2TXN, val2) end

---@deprecated
N_0xb6871b0555b02996 = EndTextCommandThefeedPostVersusTu

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCEF214315D276FD1)  
---This native does not have an official description.
---@param toggle boolean
function FlagPlayerContextInTournament(toggle) end

---@deprecated
N_0xcef214315d276fd1 = FlagPlayerContextInTournament
---@deprecated
SetIsInTournament = FlagPlayerContextInTournament

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x02CFBA0C9E9275CE)  
---This native does not have an official description.
---@param millisecondsToFlash integer
function FlashAbilityBar(millisecondsToFlash) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF2DD778C22B15BDA)  
---```
---adds a short flash to the Radar/Minimap  
---Usage: UI.FLASH_MINIMAP_DISPLAY  
---```
function FlashMinimapDisplay() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6B1DE27EE78E6A19)  
---This native does not have an official description.
---@param hudColorIndex integer
function FlashMinimapDisplayWithColor(hudColorIndex) end

---@deprecated
N_0x6b1de27ee78e6a19 = FlashMinimapDisplayWithColor

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA18AFB39081B6A1F)  
---This native does not have an official description.
---@param p0 boolean
function FlashWantedDisplay(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xEE4C0E6DBC6F2C6F)  
---This native does not have an official description.
function ForceCloseReportugcMenu() end

---@deprecated
N_0xee4c0e6dbc6f2c6f = ForceCloseReportugcMenu

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8817605C2BA76200)  
---This native does not have an official description.
function ForceCloseTextInputBox() end

---@deprecated
N_0x8817605c2ba76200 = ForceCloseTextInputBox

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1121BFA1A1A522A8)  
---```
---Doesn't actually return anything.
---```
---@return any
function ForceSonarBlipsThisFrame() end

---@deprecated
N_0x1121bfa1a1a522a8 = ForceSonarBlipsThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x56176892826A4FE8)  
---```
---Returns the current AI BLIP for the specified ped  
---```
---@param ped integer
---@return integer
function GetAiBlip(ped) end

---@deprecated
N_0x56176892826a4fe8 = GetAiBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7CD934010E115C2C)  
---This native does not have an official description.
---@param ped integer
---@return integer
function GetAiBlip_2(ped) end

---@deprecated
N_0x7cd934010e115c2c = GetAiBlip_2

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x970F608F0EE6C885)  
---This native does not have an official description.
---@param blip integer
---@return integer
function GetBlipAlpha(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDF729E8D20CF7327)  
---This native does not have an official description.
---@param blip integer
---@return integer
function GetBlipColour(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x586AFE3FF72D996E)  
---This native does not have an official description.
---@param blip integer
---@return vector3
function GetBlipCoords(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBC8DBDCA2436F7E8)  
---```
---Returns the Blip handle of given Entity.  
---```
---@param entity integer
---@return integer
function GetBlipFromEntity(entity) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x729B5F1EFBC0AAEE)  
---This native does not have an official description.
---@param blip integer
---@return integer
function GetBlipHudColour(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xFA7C7F0AADF25D09)  
---This native does not have an official description.
---@param blip integer
---@return vector3
function GetBlipInfoIdCoord(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1E314167F701DC3B)  
---This native does not have an official description.
---@param blip integer
---@return integer
function GetBlipInfoIdDisplay(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4BA4E2553AFEDC2C)  
---This native does not have an official description.
---@param blip integer
---@return integer
function GetBlipInfoIdEntityIndex(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9B6786E4C03DD382)  
---```
---This function is hard-coded to always return 0.  
---```
---@param blip integer
---@return integer
function GetBlipInfoIdPickupIndex(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBE9B0959FFD0779B)  
---```
---Returns a value based on what the blip is attached to
---1 - Vehicle
---2 - Ped
---3 - Object
---4 - Coord
---5 - unk
---6 - Pickup
---7 - Radius
---```
---@param blip integer
---@return integer
function GetBlipInfoIdType(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x003E92BA477F9D7F)  
---```
---NativeDB Introduced: v2060
---```
---@param blip integer
---@return integer
function GetBlipRotation(blip) end

---@deprecated
N_0x003e92ba477f9d7f = GetBlipRotation

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1FC877464A04FC4F)  
---Gets the sprite id of the specified blip. Blip sprite ids and images can be found [here](https://docs.fivem.net/docs/game-references/blips/).
---@param blip integer
---@return integer
function GetBlipSprite(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD484BF71050CA1EE)  
---```
---NativeDB Introduced: v1180
---```
---@param blipSprite integer
---@return integer
function GetClosestBlipOfType(blipSprite) end

---@deprecated
N_0xd484bf71050ca1ee = GetClosestBlipOfType

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2309595AD6145265)  
---```
---if (HUD::GET_CURRENT_FRONTEND_MENU_VERSION() == joaat("fe_menu_version_empty_no_background"))
---```
---@return integer
function GetCurrentFrontendMenuVersion() end

---@deprecated
N_0x2309595ad6145265 = GetCurrentFrontendMenuVersion
---@deprecated
GetCurrentFrontendMenu = GetCurrentFrontendMenuVersion

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x01A358D9128B7A86)  
---This native does not have an official description.
---@return integer
function GetCurrentWebpageId() end

---@deprecated
N_0x01a358d9128b7a86 = GetCurrentWebpageId
---@deprecated
GetActiveWebsiteId = GetCurrentWebpageId

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x97D47996FC48CBAD)  
---This native does not have an official description.
---@return integer
function GetCurrentWebsiteId() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x52F0982D7FD156B6)  
---```
---This function is hard-coded to always return 1.  
---```
---@return integer
function GetDefaultScriptRendertargetRenderId() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7B5280EBA9840C72)  
---Gets a localized string literal from a label name. This is used to get the filename of the audio conversation associated with the provided label name.
---@param labelName string
---@return string
function GetFilenameForAudioConversation(labelName) end

---@deprecated
N_0x7b5280eba9840c72 = GetFilenameForAudioConversation
---@deprecated
GetLabelText = GetFilenameForAudioConversation

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1BEDE233E6CD2A1F)  
---Also see [`GET_NEXT_BLIP_INFO_ID`](#\_0x14F96AA50D6FBEA7) for an example.
---@param blipSprite integer
---@return integer
function GetFirstBlipInfoId(blipSprite) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE3B05614DCE1D014)  
---```
---Returns the ActionScript flagValue.
---ActionScript flags are global flags that scaleforms use
---Flags found during testing
---0: Returns 1 if the web_browser keyboard is open, otherwise 0
---1: Returns 1 if the player has clicked back twice on the opening page, otherwise 0 (web_browser)
---2: Returns how many links the player has clicked in the web_browser scaleform, returns 0 when the browser gets closed
---9: Returns the current selection on the mobile phone scaleform
---There are 20 flags in total.
---```
---@param flagIndex integer
---@return integer
function GetGlobalActionscriptFlag(flagIndex) end

---@deprecated
N_0xe3b05614dce1d014 = GetGlobalActionscriptFlag

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7C9C91AB74A0360F)  
---Gets hud color RGBA parameter values by passing a hud color index (hudColorIndex).
---
---HUD colors can be found [here](https://docs.fivem.net/docs/game-references/hud-colors/)
---@param hudColorIndex integer
---@return integer, integer, integer, integer
function GetHudColour(hudColorIndex) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x223CA69A8C4417FD)  
---This native does not have an official description.
---@param id integer
---@return vector3
function GetHudComponentPosition(id) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF9904D11F1ACBEC3)  
---```
---World to relative screen coords
---this world to screen will keep the text on screen. it will keep it in the screen pos
---```
---@param worldX number
---@param worldY number
---@param worldZ number
---@return boolean, number, number
function GetHudScreenPositionFromWorldPosition(worldX, worldY, worldZ) end

---@deprecated
N_0xf9904d11f1acbec3 = GetHudScreenPositionFromWorldPosition
---@deprecated
Get_2dCoordFrom_3dCoord = GetHudScreenPositionFromWorldPosition

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF030907CCBB8A9FD)  
---```
---Returns the length of the string passed (much like strlen).  
---```
---@param string string
---@return integer
function GetLengthOfLiteralString(string) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x43E4111189E54F0E)  
---This native does not have an official description.
---@param string string
---@return integer
function GetLengthOfLiteralStringInBytes(string) end

---@deprecated
N_0x43e4111189e54f0e = GetLengthOfLiteralStringInBytes
---@deprecated
GetLengthOfString = GetLengthOfLiteralStringInBytes

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x801BD273D3A23F74)  
---```
---Returns the string length of the string from the gxt string .  
---```
---@param gxt string
---@return integer
function GetLengthOfStringWithThisTextLabel(gxt) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDCD4EC3F419D02FA)  
---This native does not have an official description.
---@return integer
function GetMainPlayerBlipId() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7E17BE53E1AAABAF)  
---Returns details of a layout changed event.
---Be sure this is called only when [`HAS_MENU_LAYOUT_CHANGED_EVENT_OCCURRED`](#\_0x2E22FEFA0100275E) returns true in a frame.
---Can only be called by one script at a time.
---Layout changed events become active whenever the menu is navigated up or down.
---@return integer, integer, integer
function GetMenuLayoutChangedEventDetails() end

---@deprecated
N_0x7e17be53e1aaabaf = GetMenuLayoutChangedEventDetails
---@deprecated
GetPauseMenuSelectionData = GetMenuLayoutChangedEventDetails

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x052991E59076E4E4)  
---```
---p0 was always 0xAE2602A3.
---```
---@param p0 integer | string
---@param p1? integer
---@return boolean, integer
function GetMenuPedBoolStat(p0, p1) end

---@deprecated
N_0x052991e59076e4e4 = GetMenuPedBoolStat

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5FBD7095FE7AE57F)  
---This native does not have an official description.
---@param p0 any
---@param p1? number
---@return boolean, number
function GetMenuPedFloatStat(p0, p1) end

---@deprecated
N_0x5fbd7095fe7ae57f = GetMenuPedFloatStat

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xEF4CED81CEBEDC6D)  
---This native does not have an official description.
---@param p0 any
---@param p1? integer
---@return boolean, integer
function GetMenuPedIntStat(p0, p1) end

---@deprecated
SetUseridsUihidden = GetMenuPedIntStat
---@deprecated
N_0xef4ced81cebedc6d = GetMenuPedIntStat

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x90A6526CF0381030)  
---This native does not have an official description.
---@param p0 any
---@param p2 any
---@param p3 any
---@return boolean, integer
function GetMenuPedMaskedIntStat(p0, p2, p3) end

---@deprecated
N_0x90a6526cf0381030 = GetMenuPedMaskedIntStat

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6E31B91145873922)  
---This native does not have an official description.
---@param x number
---@param y number
---@param z number
---@return boolean
function GetMinimapFowCoordinateIsRevealed(x, y, z) end

---@deprecated
N_0x6e31b91145873922 = GetMinimapFowCoordinateIsRevealed
---@deprecated
IsMinimapAreaRevealed = GetMinimapFowCoordinateIsRevealed

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE0130B41D3CF4574)  
---This native does not have an official description.
---@return number
function GetMinimapFowDiscoveryRatio() end

---@deprecated
N_0xe0130b41d3cf4574 = GetMinimapFowDiscoveryRatio
---@deprecated
GetMinimapRevealPercentage = GetMinimapFowDiscoveryRatio

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x632B2940C67F4EA9)  
---Gets mouse event data from scaleforms with mouse support. Must be checked every frame.
---Returns item index if using the COLOUR_SWITCHER\_02 scaleform.
---Selection types, found in MOUSE_EVENTS.as:
---MOUSE_DRAG_OUT = 0;
---MOUSE_DRAG_OVER = 1;
---MOUSE_DOWN = 2;
---MOUSE_MOVE = 3;
---MOUSE_UP = 4;
---MOUSE_PRESS = 5;
---MOUSE_RELEASE = 6;
---MOUSE_RELEASE_OUTSIDE = 7;
---MOUSE_ROLL_OUT = 8;
---MOUSE_ROLL_OVER = 9;
---MOUSE_WHEEL_UP = 10;
---MOUSE_WHEEL_DOWN = 11;
---
---Scaleforms that this works with:
---
---*   COLOUR_SWITCHER\_02
---*   MP_RESULTS_PANEL
---*   MP_NEXT_JOB_SELECTION
---*   SC_LEADERBOARD
---    Probably works with other scaleforms, needs more research.
---    In order to use this Native you MUST have controls 239, 240, 237, 238 enabled!
---    This native, due to its erroneous redundancy of the returned boolean value, works differently in C#: shifting the parameters (where `received` becomes `selectionType` and so on making the fourth parameter unused and always 0).
---@param scaleformHandle integer
---@return boolean, boolean, integer, integer, integer
function GetMouseEvent(scaleformHandle) end

---@deprecated
N_0x632b2940c67f4ea9 = GetMouseEvent
---@deprecated
GetScaleformMovieCursorSelection = GetMouseEvent

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1A6478B61C6BDC3B)  
---This native does not have an official description.
---@param name string
---@return integer
function GetNamedRendertargetRenderId(name) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5C90988E7C8E1AF4)  
---This native does not have an official description.
---@return integer
function GetNewSelectedMissionCreatorBlip() end

---@deprecated
DisableBlipNameForVar = GetNewSelectedMissionCreatorBlip
---@deprecated
N_0x5c90988e7c8e1af4 = GetNewSelectedMissionCreatorBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x14F96AA50D6FBEA7)  
---This native does not have an official description.
---@param blipSprite integer
---@return integer
function GetNextBlipInfoId(blipSprite) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3F0CF9CB7E589B88)  
---This native does not have an official description.
---@return integer
function GetNorthRadarBlip() end

---@deprecated
N_0x3f0cf9cb7e589b88 = GetNorthRadarBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9A3FF3DE163034E8)  
---This native does not have an official description.
---@return integer
function GetNumberOfActiveBlips() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5BFF36D6ED83E0AE)  
---This native does not have an official description.
---@return vector3
function GetPauseMenuPosition() end

---@deprecated
GetPauseMenuCursorPosition = GetPauseMenuPosition
---@deprecated
N_0x5bff36d6ed83e0ae = GetPauseMenuPosition

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x36C1451A88A09630)  
---This native does not have an official description.
---@return integer, integer
function GetPauseMenuSelection() end

---@deprecated
N_0x36c1451a88a09630 = GetPauseMenuSelection

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x272ACD84970869C5)  
---```cpp
---enum ePauseMenuState
---{
---    PM_INACTIVE 	 =  0,
---    PM_STARTING_UP 	 =  5,
---    PM_RESTARTING 	 = 10,
---    PM_READY 		 = 15,
---    PM_IN_STORE 	 = 20,
---    PM_IN_SC_MENU 	 = 25,
---    PM_SHUTTING_DOWN = 30,
---    PM_IN_VIDEOEDITOR = 35,
---}
---```
---@return integer
function GetPauseMenuState() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDB88A37483346780)  
---```
---This gets the height of the FONT and not the total text. You need to get the number of lines your text uses, and get the height of a newline (I'm using a smaller value) to get the total text height.
---Old name: _GET_TEXT_SCALE_HEIGHT
---```
---@param size number
---@param font integer
---@return number
function GetRenderedCharacterHeight(size, font) end

---@deprecated
N_0xdb88a37483346780 = GetRenderedCharacterHeight
---@deprecated
GetTextScaleHeight = GetRenderedCharacterHeight

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4A9923385BDB9DAD)  
---This native does not have an official description.
---@return integer
function GetStandardBlipEnumId() end

---@deprecated
N_0x4a9923385bdb9dad = GetStandardBlipEnumId
---@deprecated
GetLevelBlipSprite = GetStandardBlipEnumId

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD0EF8A959B8A4CB9)  
---Converts the hash of a street name into a readable string. To retrieve a hash for a given (street) coordinate, see [`GET_STREET_NAME_AT_COORD`](#\_0x2EB41072B4C1E4C0).
---@param hash integer | string
---@return string
function GetStreetNameFromHashKey(hash) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x169BD9382084C8C0)  
---```
---Returns a substring of a specified length starting at a specified position.
---Example:
---// Get "STRING" text from "MY_STRING"
---subStr = HUD::_GET_TEXT_SUBSTRING("MY_STRING", 3, 6);
---```
---@param text string
---@param position integer
---@param length integer
---@return string
function GetTextSubstring(text, position, length) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB2798643312205C5)  
---```
---Returns a substring of a specified length starting at a specified position. The result is guaranteed not to exceed the specified max length.
---NOTE: The 'maxLength' parameter might actually be the size of the buffer that is returned. More research is needed. -CL69
---Example:
---// Condensed example of how Rockstar uses this function
---strLen = HUD::GET_LENGTH_OF_LITERAL_STRING(MISC::GET_ONSCREEN_KEYBOARD_RESULT());
---subStr = HUD::_GET_TEXT_SUBSTRING_SAFE(MISC::GET_ONSCREEN_KEYBOARD_RESULT(), 0, strLen, 63);
-----
---"fm_race_creator.ysc", line 85115:
---// parameters modified for clarity
---BOOL sub_8e5aa(char *text, int length) {
---    for (i = 0; i <= (length - 2); i += 1) {
---        if (!MISC::ARE_STRINGS_EQUAL(HUD::_GET_TEXT_SUBSTRING_SAFE(text, i, i + 1, 1), " ")) {
---            return FALSE;
---        }
---    }
---    return TRUE;
---}
---```
---@param text string
---@param position integer
---@param length integer
---@param maxLength integer
---@return string
function GetTextSubstringSafe(text, position, length, maxLength) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCE94AEBA5D82908A)  
---```
---Returns a substring that is between two specified positions. The length of the string will be calculated using (endPosition - startPosition).
---Example:
---// Get "STRING" text from "MY_STRING"
---subStr = HUD::_GET_TEXT_SUBSTRING_SLICE("MY_STRING", 3, 9);
---// Overflows are possibly replaced with underscores (needs verification)
---subStr = HUD::_GET_TEXT_SUBSTRING_SLICE("MY_STRING", 3, 10); // "STRING_"?
---```
---@param text string
---@param startPosition integer
---@param endPosition integer
---@return string
function GetTextSubstringSlice(text, startPosition, endPosition) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x81DF9ABA6C83DFF9)  
---```
---NativeDB Introduced: v1290
---```
---@return integer
function GetWarningMessageTitleHash() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x186E5D252FA50E7D)  
---This native does not have an official description.
---@return integer
function GetWaypointBlipEnumId() end

---@deprecated
GetBlipInfoIdIterator = GetWaypointBlipEnumId

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xAC0BFBDC3BE00E14)  
---```
---p1 is either 1 or 2 in the PC scripts.  
---```
---
---This native is used to "give"/duplicate a player ped to a frontend menu as configured via the `ACTIVATE_FRONTEND_MENU` native, you first must utilize the [CLONE_PED](#\_0xEF29A16337FACADB) to clone said ped.
---@param ped integer
---@param p1 integer
function GivePedToPauseMenu(ped, p1) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x02245FE4BED318B8)  
---This native does not have an official description.
---@param slot integer
---@return boolean
function HasAdditionalTextLoaded(slot) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA277800A9EAE340E)  
---```
---HAS_*
---```
---@return boolean
function HasDirectorModeBeenTriggered() end

---@deprecated
N_0xa277800a9eae340e = HasDirectorModeBeenTriggered

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2E22FEFA0100275E)  
---Make sure to use [`GET_MENU_LAYOUT_CHANGED_EVENT_DETAILS`](#\_0x7E17BE53E1AAABAF) when this function returns true in a frame.
---@return boolean
function HasMenuLayoutChangedEventOccurred() end

---@deprecated
N_0x2e22fefa0100275e = HasMenuLayoutChangedEventOccurred

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xADBF060E2B30C5BC)  
---```
---Checks if the specified gxt has loaded into the passed slot.  
---```
---@param gxt string
---@param slot integer
---@return boolean
function HasThisAdditionalTextLoaded(gxt, slot) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA4DEDE28B1814289)  
---```
---HIDE_*_THIS_FRAME
---
---Hides area and vehicle name HUD components for one frame.
---```
function HideAreaAndVehicleNameThisFrame() end

---@deprecated
N_0xa4dede28b1814289 = HideAreaAndVehicleNameThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD46923FC481CA285)  
---This native does not have an official description.
function HideHelpTextThisFrame() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x719FF505F097FD20)  
---```
---I think this works, but seems to prohibit switching to other weapons (or accessing the weapon wheel)  
---```
function HideHudAndRadarThisFrame() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6806C51AD12B83B8)  
---This function hides various HUD (Heads-up Display) components.
---
---Listed below are the integers and the corresponding HUD component.
---
---*   1 : WANTED_STARS
---*   2 : WEAPON_ICON
---*   3 : CASH
---*   4 : MP_CASH
---*   5 : MP_MESSAGE
---*   6 : VEHICLE_NAME
---*   7 : AREA_NAME
---*   8 : VEHICLE_CLASS
---*   9 : STREET_NAME
---*   10 : HELP_TEXT
---*   11 : FLOATING_HELP_TEXT\_1
---*   12 : FLOATING_HELP_TEXT\_2
---*   13 : CASH_CHANGE
---*   14 : RETICLE
---*   15 : SUBTITLE_TEXT
---*   16 : RADIO_STATIONS
---*   17 : SAVING_GAME
---*   18 : GAME_STREAM
---*   19 : WEAPON_WHEEL
---*   20 : WEAPON_WHEEL_STATS
---*   21 : HUD_COMPONENTS
---*   22 : HUD_WEAPONS
---
---These integers also work for the [`SHOW_HUD_COMPONENT_THIS_FRAME`](#\_0x0B4DF1FA60C0E664) native, but instead shows the HUD Component.
---@param id integer
function HideHudComponentThisFrame(id) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4B0311D3CDC4648F)  
---This native does not have an official description.
function HideLoadingOnFadeThisFrame() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5FBAE526203990C9)  
---This native does not have an official description.
function HideMinimapExteriorMapThisFrame() end

---@deprecated
DisableRadarThisFrame = HideMinimapExteriorMapThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x20FE7FDFEEAD38C0)  
---This native does not have an official description.
function HideMinimapInteriorMapThisFrame() end

---@deprecated
N_0x20fe7fdfeead38c0 = HideMinimapInteriorMapThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x532CFF637EF80148)  
---This native does not have an official description.
---@param blip integer
function HideNumberOnBlip(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE374C498D8BADC14)  
---This native does not have an official description.
---@param id integer
function HideScriptedHudComponentThisFrame(id) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x488043841BBE156F)  
---Displays loading screen tips.
---Seems to do the same as [`_THEFEED_DISPLAY_LOADING_SCREEN_TIPS`](#\_0x15CFA549788D35EF).
---Requires [`THEFEED_AUTO_POST_GAMETIPS_ON`](#0\_x56C8B608CFD49854) to be called beforehand.
---Call [`_THEFEED_DISABLE_LOADING_SCREEN_TIPS`](#\_0x32888337579A5970) to disable immediately, or [`THEFEED_AUTO_POST_GAMETIPS_OFF`](#\_0xADED7F5748ACAFE6) to disable after the current tip.
---
---Example result:
---![](https://i.imgur.com/hzaHuPb.png)
function HudDisplayLoadingScreenTips() end

---@deprecated
N_0x488043841bbe156f = HudDisplayLoadingScreenTips

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xEB354E5376BC81A7)  
---```
---Forces the weapon wheel to show/hide.
---```
---@param show boolean
function HudForceWeaponWheel(show) end

---@deprecated
N_0xeb354e5376bc81a7 = HudForceWeaponWheel
---@deprecated
ShowWeaponWheel = HudForceWeaponWheel

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x72C1056D678BB7D8)  
---```
---Set the active slotIndex in the wheel weapon to the slot associated with the provided Weapon hash
---```
---@param weaponHash integer | string
function HudSetWeaponWheelTopSlot(weaponHash) end

---@deprecated
N_0x72c1056d678bb7d8 = HudSetWeaponWheelTopSlot
---@deprecated
HudWeaponWheelSetSlotHash = HudSetWeaponWheelTopSlot

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA48931185F0536FE)  
---```
---Returns the weapon hash to the selected/highlighted weapon in the wheel
---```
---@return integer
function HudWeaponWheelGetSelectedHash() end

---@deprecated
N_0xa48931185f0536fe = HudWeaponWheelGetSelectedHash

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA13E93403F26C812)  
---```
---Returns the weapon hash active in a specific weapon wheel slotList
---```
---@param weaponTypeIndex integer
---@return integer
function HudWeaponWheelGetSlotHash(weaponTypeIndex) end

---@deprecated
N_0xa13e93403f26c812 = HudWeaponWheelGetSlotHash

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x14C9FDCC41F81F63)  
---```
---Sets a global that disables many weapon input tasks (shooting, aiming, etc.). Does not work with vehicle weapons, only used in selector.ysc
---```
---@param toggle boolean
function HudWeaponWheelIgnoreControlInput(toggle) end

---@deprecated
N_0x14c9fdcc41f81f63 = HudWeaponWheelIgnoreControlInput

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0AFC4AF510774B47)  
---```
---Calling this each frame, stops the player from receiving a weapon via the weapon wheel.
---```
function HudWeaponWheelIgnoreSelection() end

---@deprecated
BlockWeaponWheelThisFrame = HudWeaponWheelIgnoreSelection
---@deprecated
N_0x0afc4af510774b47 = HudWeaponWheelIgnoreSelection

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA5E41FD83AD6CEF0)  
---This native does not have an official description.
---@param blip integer
---@return boolean
function IsBlipFlashing(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE41CA53051197A27)  
---This native does not have an official description.
---@param blip integer
---@return boolean
function IsBlipOnMinimap(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDA5F8727EB75B926)  
---This native does not have an official description.
---@param blip integer
---@return boolean
function IsBlipShortRange(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2432784ACA090DA4)  
---This native does not have an official description.
---@param hudIndex integer
---@return boolean
function IsFloatingHelpTextOnScreen(hudIndex) end

---@deprecated
N_0x2432784aca090da4 = IsFloatingHelpTextOnScreen

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3BAB9A4E4F2FF5C7)  
---This native does not have an official description.
---@return boolean
function IsFrontendReadyForControl() end

---@deprecated
N_0x3bab9a4e4f2ff5c7 = IsFrontendReadyForControl

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4D79439A6B55AC67)  
---This native does not have an official description.
---@return boolean
function IsHelpMessageBeingDisplayed() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x327EDEEEAC55C369)  
---This native does not have an official description.
---@return boolean
function IsHelpMessageFadingOut() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDAD37F45428801AE)  
---This native does not have an official description.
---@return boolean
function IsHelpMessageOnScreen() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4167EFE0527D706E)  
---This native does not have an official description.
---@return boolean
function IsHoveringOverMissionCreatorBlip() end

---@deprecated
N_0x4167efe0527d706e = IsHoveringOverMissionCreatorBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBC4C9EA5391ECC0D)  
---```
---Full list of components below  
---HUD = 0;  
---HUD_WANTED_STARS = 1;  
---HUD_WEAPON_ICON = 2;  
---HUD_CASH = 3;  
---HUD_MP_CASH = 4;  
---HUD_MP_MESSAGE = 5;  
---HUD_VEHICLE_NAME = 6;  
---HUD_AREA_NAME = 7;  
---HUD_VEHICLE_CLASS = 8;  
---HUD_STREET_NAME = 9;  
---HUD_HELP_TEXT = 10;  
---HUD_FLOATING_HELP_TEXT_1 = 11;  
---HUD_FLOATING_HELP_TEXT_2 = 12;  
---HUD_CASH_CHANGE = 13;  
---HUD_RETICLE = 14;  
---HUD_SUBTITLE_TEXT = 15;  
---HUD_RADIO_STATIONS = 16;  
---HUD_SAVING_GAME = 17;  
---HUD_GAME_STREAM = 18;  
---HUD_WEAPON_WHEEL = 19;  
---HUD_WEAPON_WHEEL_STATS = 20;  
---MAX_HUD_COMPONENTS = 21;  
---MAX_HUD_WEAPONS = 22;  
---MAX_SCRIPTED_HUD_COMPONENTS = 141;  
---```
---@param id integer
---@return boolean
function IsHudComponentActive(id) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA86478C6958735C5)  
---This native does not have an official description.
---@return boolean
function IsHudHidden() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1930DFA731813EC4)  
---This native does not have an official description.
---@return boolean
function IsHudPreferenceSwitchedOn() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7984C03AA5CC2F41)  
---This native does not have an official description.
---@return boolean
function IsMessageBeingDisplayed() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xAF754F20EB5CD51A)  
---This native does not have an official description.
---@return boolean
function IsMinimapRendering() end

---@deprecated
N_0xaf754f20eb5cd51a = IsMinimapRendering
---@deprecated
IsRadarEnabled = IsMinimapRendering

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x26F49BF3381D933D)  
---This native does not have an official description.
---@param blip integer
---@return boolean
function IsMissionCreatorBlip(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3D9ACB1EB139E702)  
---**Note:** The buttons need to support mouse (with the `TOGGLE_MOUSE_SUPPORT` scaleform movie method) for it to return `true`.
---@return boolean
function IsMouseRolledOverInstructionalButtons() end

---@deprecated
N_0x3d9acb1eb139e702 = IsMouseRolledOverInstructionalButtons
---@deprecated
IsMouseCursorAboveInstructionalButtons = IsMouseRolledOverInstructionalButtons

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4E929E7A5796FD26)  
---This native does not have an official description.
---@param gamerTagId integer
---@return boolean
function IsMpGamerTagActive(gamerTagId) end

---@deprecated
N_0x4e929e7a5796fd26 = IsMpGamerTagActive

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x595B5178E412E199)  
---This native does not have an official description.
---@param gamerTagId integer
---@return boolean
function IsMpGamerTagFree(gamerTagId) end

---@deprecated
AddTrevorRandomModifier = IsMpGamerTagFree

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6E0EB3EB47C8D7AA)  
---This native does not have an official description.
---@return boolean
function IsMpGamerTagMovieActive() end

---@deprecated
N_0x6e0eb3eb47c8d7aa = IsMpGamerTagMovieActive
---@deprecated
HasMpGamerTag = IsMpGamerTagMovieActive

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB118AF58B5F332A1)  
---```
---Returns whether or not the text chat (MULTIPLAYER_CHAT Scaleform component) is active.  
---```
---@return boolean
function IsMultiplayerChatActive() end

---@deprecated
IsTextChatActive = IsMultiplayerChatActive

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x113750538FA31298)  
---This native does not have an official description.
---@param modelHash integer | string
---@return boolean
function IsNamedRendertargetLinked(modelHash) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x78DCDC15C9F116B4)  
---This native does not have an official description.
---@param name string
---@return boolean
function IsNamedRendertargetRegistered(name) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4E3CD0EF8A489541)  
---This native does not have an official description.
---@return any
function IsNavigatingMenuContent() end

---@deprecated
N_0x4e3cd0ef8a489541 = IsNavigatingMenuContent

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6F72CD94F7B5B68C)  
---Returns the same as `IS_SOCIAL_CLUB_ACTIVE`.
---@return boolean
function IsOnlinePoliciesMenuActive() end

---@deprecated
N_0x6f72cd94f7b5b68c = IsOnlinePoliciesMenuActive

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB0034A223497FFCB)  
---This native does not have an official description.
---@return boolean
function IsPauseMenuActive() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1C491717107431C7)  
---This native does not have an official description.
---@return boolean
function IsPauseMenuRestarting() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9049FE339D5F6F6F)  
---This native does not have an official description.
---@return boolean
function IsPausemapInInteriorMode() end

---@deprecated
N_0x9049fe339d5f6f6f = IsPausemapInInteriorMode
---@deprecated
IsMinimapInInterior = IsPausemapInInteriorMode

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x157F93B036700462)  
---This native does not have an official description.
---@return boolean
function IsRadarHidden() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9EB6522EA68F22FE)  
---This native does not have an official description.
---@return boolean
function IsRadarPreferenceSwitchedOn() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9135584D09A3437E)  
---This native does not have an official description.
---@return boolean
function IsReportugcMenuOpen() end

---@deprecated
N_0x9135584d09a3437e = IsReportugcMenuOpen

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDD100EB17A94FF65)  
---This native does not have an official description.
---@param id integer
---@return boolean
function IsScriptedHudComponentActive(id) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x09C0403ED9A751C2)  
---This native does not have an official description.
---@param id integer
---@return boolean
function IsScriptedHudComponentHiddenThisFrame(id) end

---@deprecated
N_0x09c0403ed9a751c2 = IsScriptedHudComponentHiddenThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC406BE343FC4B9AF)  
---This native does not have an official description.
---@return boolean
function IsSocialClubActive() end

---@deprecated
N_0xc406be343fc4b9af = IsSocialClubActive

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8B6817B71B85EBF0)  
---This native does not have an official description.
---@param p0 integer
---@return boolean
function IsStreamingAdditionalText(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xAD6DACA4BA53E0A4)  
---This native does not have an official description.
---@return boolean
function IsSubtitlePreferenceSwitchedOn() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xEB709A36958ABE0D)  
---When this native returns true, do not call [`SET_MP_GAMER_TAG_NAME`](#\_0xDEA2B8283BAA3944).
---@param playerId integer
---@return boolean
function IsUpdatingMpGamerTagNameAndCrewDetails(playerId) end

---@deprecated
N_0xeb709a36958abe0d = IsUpdatingMpGamerTagNameAndCrewDetails
---@deprecated
HasMpGamerTag_2 = IsUpdatingMpGamerTagNameAndCrewDetails
---@deprecated
HasMpGamerTagCrewFlagsSet = IsUpdatingMpGamerTagNameAndCrewDetails
---@deprecated
IsValidMpGamerTagMovie = IsUpdatingMpGamerTagNameAndCrewDetails

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE18B138FABC53103)  
---Returns true if a Warning Message or ReportUGC menu is active.
---@return boolean
function IsWarningMessageActive() end

---@deprecated
IsMedicalDisabled = IsWarningMessageActive

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xAF42195A42C63BBA)  
---This native does not have an official description.
---@return boolean
function IsWarningMessageReadyForControl() end

---@deprecated
N_0xaf42195a42c63bba = IsWarningMessageReadyForControl
---@deprecated
IsWarningMessageActive_2 = IsWarningMessageReadyForControl

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1DD1F58F493F1DA5)  
---This native does not have an official description.
---@return boolean
function IsWaypointActive() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF6C09E276AEB3F2D)  
---This native does not have an official description.
---@param modelHash integer | string
function LinkNamedRendertarget(modelHash) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x299FAEBB108AE05B)  
---```
---Locks the minimap to the specified angle in integer degrees.  
---angle: The angle in whole degrees. If less than 0 or greater than 360, unlocks the angle.  
---```
---@param angle integer
function LockMinimapAngle(angle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1279E861A329E73F)  
---```
---Locks the minimap to the specified world position.  
---```
---@param x number
---@param y number
function LockMinimapPosition(x, y) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2162C446DFDF38FD)  
---```
---Not present in retail version of the game, actual definiton seems to be
---_LOG_DEBUG_INFO(const char* category, const char* debugText);
---```
---@param p0 string
function LogDebugInfo(p0) end

---@deprecated
N_0x2162c446dfdf38fd = LogDebugInfo

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x04655F9D075D0AE5)  
---```
---SET_*
---```
---@param toggle boolean
function N_0x04655f9d075d0ae5(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0C698D8F099174C7)  
---```
---NativeDB Introduced: v1180
---```
---@param p0 any
function N_0x0c698d8f099174c7(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0CF54F20DE43879C)  
---This native does not have an official description.
---@param p0 any
function N_0x0cf54f20de43879c(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x211C4EF450086857)  
---**This native does absolutely nothing, just a nullsub**
function N_0x211c4ef450086857() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x214CD562A939246A)  
---```
---HAS_S*
---```
---@return boolean
function N_0x214cd562a939246a() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x243296A510B562B6)  
---```
---NativeDB Introduced: v2060
---```
function N_0x243296a510b562b6() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x24A49BEAF468DC90)  
---This native does not have an official description.
---@param p0 any
---@param p2 any
---@param p3 any
---@param p4 any
---@return boolean, integer
function N_0x24a49beaf468dc90(p0, p2, p3, p4) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2790F4B17D098E26)  
---```
---SET_F*
---```
---@param toggle boolean
function N_0x2790f4b17d098e26(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2C173AE2BDB9385E)  
---GET_BLIP_\*
---Seems to always return 0 from what I can tell. I've tried a lot of different blip related natives and it always seems to return 0. Decompiled scripts always pass a blip handle as p0.
---@param blip integer
---@return integer
function N_0x2c173ae2bdb9385e(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2C9F302398E13141)  
---Correct native name lies between SET_BLIP_SPRITE and SET_RADIUS_BLIP_EDGE alphabetically.
---@param blip integer
---@param p1 any
function N_0x2c9f302398e13141(blip, p1) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2F057596F2BD0061)  
---```
---Appears to return whether the player is using the pause menu store. Can't be sure though.  
---```
---@return boolean
function N_0x2f057596f2bd0061() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x35A3CD97B2C0A6D2)  
---```
---NativeDB Introduced: v1290
---```
---@param blip integer
function N_0x35a3cd97b2c0a6d2(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4B5B620C9B59ED34)  
---This native does not have an official description.
---@param p0 any
---@param p1 any
function N_0x4b5b620c9b59ed34(p0, p1) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x55F5A5F07134DE60)  
---```
---NativeDB Introduced: v1180
---```
function N_0x55f5a5f07134de60() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x57D760D55F54E071)  
---```
---FORCE_*
---```
---@param p0 integer
function N_0x57d760d55f54e071(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x593FEAE1F73392D4)  
---This native does not have an official description.
---@return any
function N_0x593feae1f73392d4() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x62E849B7EB28E770)  
---This native does not have an official description.
---@param p0 boolean
function N_0x62e849b7eb28e770(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x66E7CB63C97B7D20)  
---This native does not have an official description.
---@return any
function N_0x66e7cb63c97b7d20() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7C226D5346D4D10A)  
---This native does not have an official description.
---@param p0 any
function N_0x7c226d5346d4d10a(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x801879A9B4F4B2FB)  
---```
---IS_*
---```
---@return boolean
function N_0x801879a9b4f4b2fb() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x817B86108EB94E51)  
---```
---UI::_817B86108EB94E51(1, &g_189F36._f10CD1[0/*16*/], &g_189F36._f10CD1[1/*16*/], &g_189F36._f10CD1[2/*16*/], &g_189F36._f10CD1[3/*16*/], &g_189F36._f10CD1[4/*16*/], &g_189F36._f10CD1[5/*16*/], &g_189F36._f10CD1[6/*16*/], &g_189F36._f10CD1[7/*16*/]);  
---```
---@param p0 boolean
---@return integer, integer, integer, integer, integer, integer, integer, integer
function N_0x817b86108eb94e51(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8410C5E0CD847B9D)  
---```
---NativeDB Introduced: v1290
---```
function N_0x8410c5e0cd847b9d() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8F08017F9D7C47BD)  
---This native does not have an official description.
---@param p0 any
---@param p2 any
---@return boolean, integer
function N_0x8f08017f9d7c47bd(p0, p2) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x98C3CF913D895111)  
---```
---GET_F*
---```
---@param string string
---@param length integer
---@return string
function N_0x98c3cf913d895111(string, length) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9FCB3CBFB3EAD69A)  
---SET_C\*
---
---```
---NativeDB Introduced: v1734
---```
---@param p0 integer
---@param p1 number
function N_0x9fcb3cbfb3ead69a(p0, p1) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA17784FCA9548D15)  
---This native does not have an official description.
---@param p0 any
---@param p1 any
---@param p2 any
function N_0xa17784fca9548d15(p0, p1, p2) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA238192F33110615)  
---This native does not have an official description.
---@return boolean, integer, integer, integer
function N_0xa238192f33110615() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB552929B85FC27EC)  
---This native does not have an official description.
---@param p0 any
---@param p1 any
function N_0xb552929b85fc27ec(p0, p1) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB7B873520C84C118)  
---SET_C\*
---
---```
---NativeDB Introduced: v1734
---```
function N_0xb7b873520c84c118() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBA8D65C1C65702E5)  
---```
---FORCE_*
---```
---@param toggle boolean
function N_0xba8d65c1c65702e5(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC2D2AD9EAAE265B8)  
---```
---Getter for 0xCD74233600C4EA6B
---
---GET_*
---```
---@return boolean
function N_0xc2d2ad9eaae265b8() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC594B315EDF2D4AF)  
---This native does not have an official description.
---@param ped integer
function N_0xc594b315edf2d4af(ped) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC8E1071177A23BE5)  
---This native does not have an official description.
---@return boolean, integer, integer, integer
function N_0xc8e1071177a23be5() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCA6B2F7CE32AB653)  
---This native does not have an official description.
---@param p0 any
---@param p2 any
---@return boolean, integer
function N_0xca6b2f7ce32ab653(p0, p2) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCD74233600C4EA6B)  
---```
---Setter for 0xC2D2AD9EAAE265B8
---
---SET_*
---```
---@param toggle boolean
function N_0xcd74233600c4ea6b(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD1942374085C8469)  
---This native does not have an official description.
---@param p0 any
function N_0xd1942374085c8469(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD2049635DEB9C375)  
---**This native does absolutely nothing, just a nullsub**
function N_0xd2049635deb9c375() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDAF87174BE7454FF)  
---This native does not have an official description.
---@param p0 any
---@return boolean
function N_0xdaf87174be7454ff(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDE03620F8703A9DF)  
---This native does not have an official description.
---@return any
function N_0xde03620f8703a9df() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE4C3B169876D33D7)  
---```
---NativeDB Introduced: v1290
---```
---@param p0 any
function N_0xe4c3b169876d33d7(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xEB81A3DADD503187)  
---```
---NativeDB Introduced: v1290
---```
function N_0xeb81a3dadd503187() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF13FE2A80C05C561)  
---This native does not have an official description.
---@return boolean
function N_0xf13fe2a80c05c561() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF284AC67940C6812)  
---This native does not have an official description.
---@return any
function N_0xf284ac67940c6812() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF83D0FEBE75E62C9)  
---```
---NativeDB Added Parameter 9: int hudColour
---NativeDB Introduced: v1290
---```
---
---Sets the 'data' for a cone for a blip
---
---See [here](https://docs.fivem.net/docs/game-references/hud-colors/) for the hud colours for the cone
---
---Name in scripts: `SETUP_FAKE_CONE_DATA()`
---
---For people who don't know how to convert degrees to radians and the other way around:
---
---```
---degrees = radians * 180 / pi
---radians = degrees * pi / 180
---```
---@param blip integer
---@param p1 any
---@param p2 any
---@param width number
---@param p4 any
---@param length number
---@param heading number
---@param p7 any
function N_0xf83d0febe75e62c9(blip, p1, p2, width, p4, length, heading, p7) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x805D7CBB36FD6C4C)  
---This native does not have an official description.
function OpenOnlinePoliciesMenu() end

---@deprecated
ShowSocialClubLegalScreen = OpenOnlinePoliciesMenu

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x523A590C1A3CC0D3)  
---```
---Shows a menu for reporting UGC content.
---```
function OpenReportugcMenu() end

---@deprecated
N_0x523a590c1a3cc0d3 = OpenReportugcMenu
---@deprecated
DisplayJobReport = OpenReportugcMenu

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x75D3691713C3B05A)  
---Uses the `SOCIAL_CLUB2` scaleform.
function OpenSocialClubMenu() end

---@deprecated
N_0x75d3691713c3b05a = OpenSocialClubMenu

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF47E567B3630DD12)  
---This native does not have an official description.
---@param p0 integer
---@param hudColor integer
function OverrideMultiplayerChatColour(p0, hudColor) end

---@deprecated
N_0xf47e567b3630dd12 = OverrideMultiplayerChatColour

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6A1738B4323FE2D9)  
---This native does not have an official description.
---@param gxtEntryHash integer | string
function OverrideMultiplayerChatPrefix(gxtEntryHash) end

---@deprecated
N_0x6a1738b4323fe2d9 = OverrideMultiplayerChatPrefix

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDD564BDD0472C936)  
---Activates the specified frontend menu context.
---
---pausemenu.xml defines some specific menu options using 'context'. Context is basically a 'condition'.
---
---The `*ALL*` part of the context means that whatever is being defined, will be active when any or all of those conditions after `*ALL*` are met.
---
---The `*NONE*` part of the context section means that whatever is being defined, will NOT be active if any or all of the conditions after `*NONE*` are met.
---
---This basically allows you to hide certain menu sections, or things like instructional buttons.
---
---See the old description below for more info.
---
---***
---
---> Seems to add/set the current menu context (to show/hide buttons?)
---> Pausemenu.xml:
---> `<Contexts>*ALL*, DISPLAY_CORONA_BUTTONS, *NONE*, BET_LOCKED, BET_AVAILABLE, SCROLL_OPTION</Contexts>`
---> Code:
--->
---> ```
---> if (...) {
--->     sub_bbd34(a_0, 0, "FM_BET_HELP");
--->     UI::PAUSE_MENU_ACTIVATE_CONTEXT(${bet_available}); // This native
--->     UI::OBJECT_DECAL_TOGGLE(${bet_locked});
---> } else {
--->     sub_bbd34(a_0, 0, "");
--->     UI::OBJECT_DECAL_TOGGLE(${bet_available});
--->     UI::PAUSE_MENU_ACTIVATE_CONTEXT(${bet_locked}); // This native
---> }
---> ```
--->
---> OBJECT_DECAL_TOGGLE seems to remove a context, It also has a hash collision
---> // Old
---> Scripts do not make this native's purpose clear. However, this native most likely has something to do with decals since in nearly every instance, "OBJECT_DECAL_TOGGLE" is called prior.
---@param hash integer | string
function PauseMenuActivateContext(hash) end

---@deprecated
N_0xdd564bdd0472c936 = PauseMenuActivateContext
---@deprecated
AddFrontendMenuContext = PauseMenuActivateContext

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x444D8CF241EC25C5)  
---This native does not have an official description.
---@param contextHash integer | string
function PauseMenuDeactivateContext(contextHash) end

---@deprecated
ObjectDecalToggle = PauseMenuDeactivateContext

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9245E81072704B8A)  
---Disables the loading spinner in Pause Menu when switching from one header tab to another.
---@param toggle boolean
function PauseMenuDisableBusyspinner(toggle) end

---@deprecated
N_0x9245e81072704b8a = PauseMenuDisableBusyspinner

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x359AF31A4B52F5ED)  
---This native does not have an official description.
---@return integer
function PauseMenuGetMouseHoverIndex() end

---@deprecated
N_0x359af31a4b52f5ed = PauseMenuGetMouseHoverIndex
---@deprecated
PauseMenuGetIndexOfMouseHoveredSlot = PauseMenuGetMouseHoverIndex

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x13C4B962653A5280)  
---This native does not have an official description.
---@return integer
function PauseMenuGetMouseHoverUniqueId() end

---@deprecated
N_0x13c4b962653a5280 = PauseMenuGetMouseHoverUniqueId
---@deprecated
PauseMenuGetUniqueIdOfMouseHoveredSlot = PauseMenuGetMouseHoverUniqueId

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x84698AB38D0C6636)  
---This native does not have an official description.
---@param contextHash integer | string
---@return boolean
function PauseMenuIsContextActive(contextHash) end

---@deprecated
N_0x84698ab38d0c6636 = PauseMenuIsContextActive

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2A25ADC48F87841F)  
---This native does not have an official description.
---@return any
function PauseMenuIsContextMenuActive() end

---@deprecated
N_0x2a25adc48f87841f = PauseMenuIsContextMenuActive

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4895BDEA16E7C080)  
---Updates instructional buttons in Pause Menu after menu contexts have been toggled. p0 purpose is currently unknown, only 0 is used in scripts.
---@param p0 integer
function PauseMenuRedrawInstructionalButtons(p0) end

---@deprecated
EnableDeathbloodSeethrough = PauseMenuRedrawInstructionalButtons
---@deprecated
N_0x4895bdea16e7c080 = PauseMenuRedrawInstructionalButtons

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC78E239AC5B2DDB9)  
---Sets a loading icon in the pause menu.
---@param bVisible boolean
---@param iColumnID integer
---@param iSpinnerIndex integer
function PauseMenuSetBusySpinner(bVisible, iColumnID, iSpinnerIndex) end

---@deprecated
N_0xc78e239ac5b2ddb9 = PauseMenuSetBusySpinner

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF06EBB91A81E09E3)  
---Shows this warning message when trying to switch pause menu header tabs:
---![](https://imgur.com/a/5jugFi9)
---@param setWarn boolean
function PauseMenuSetWarnOnTabChange(setWarn) end

---@deprecated
N_0xf06ebb91a81e09e3 = PauseMenuSetWarnOnTabChange

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x77F16B447824DA6C)  
---Sets current pause menu page/component to the specified value.
---Available page IDs: https://pastebin.com/qxuhwjPT
---@param pageId integer
function PauseMenuceptionGoDeeper(pageId) end

---@deprecated
N_0x77f16b447824da6c = PauseMenuceptionGoDeeper

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCDCA26E80FAECB8F)  
---Forces the Pause Menu to back out of unique pages such as Awards, Unlocks, Key Bindings etc
function PauseMenuceptionTheKick() end

---@deprecated
N_0xcdca26e80faecb8f = PauseMenuceptionTheKick

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2DE6C5E2E996F178)  
---Toggles pause menu map rendering.
---@param enabled boolean
function PauseToggleFullscreenMap(enabled) end

---@deprecated
N_0x2de6c5e2e996f178 = PauseToggleFullscreenMap

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC65AB383CD91DF98)  
---This native does not have an official description.
function PreloadBusyspinner() end

---@deprecated
N_0xc65ab383cd91df98 = PreloadBusyspinner

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x742D6FD43115AF73)  
---This native does not have an official description.
---@param blip integer
function PulseBlip(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x551DF99658DB6EE8)  
---```
---Add a BLIP_GALLERY at the specific coordinate. Used in fm_maintain_transition_players to display race track points.
---```
---@param x number
---@param y number
---@param z number
---@return any
function RaceGalleryAddBlip(x, y, z) end

---@deprecated
N_0x551df99658db6ee8 = RaceGalleryAddBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5354C5BA2EA868A4)  
---```
---If toggle is true, the map is shown in full screen
---If toggle is false, the map is shown in normal mode
---```
---@param toggle boolean
function RaceGalleryFullscreen(toggle) end

---@deprecated
N_0x5354c5ba2ea868a4 = RaceGalleryFullscreen
---@deprecated
SetMapFullScreen = RaceGalleryFullscreen

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1EAE6DD17B7A5EFA)  
---```
---Sets the sprite of the next BLIP_GALLERY blip, values used in the native scripts: 143 (ObjectiveBlue), 144 (ObjectiveGreen), 145 (ObjectiveRed), 146 (ObjectiveYellow).
---```
---@param spriteId integer
function RaceGalleryNextBlipSprite(spriteId) end

---@deprecated
N_0x1eae6dd17b7a5efa = RaceGalleryNextBlipSprite

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x81FA173F170560D1)  
---This native does not have an official description.
function RefreshWaypoint() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x57D9C12635E25CE3)  
---This native does not have an official description.
---@param name string
---@param p1 boolean
---@return boolean
function RegisterNamedRendertarget(name, p1) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x14621BB1DF14E2B2)  
---Enables frontend (works in custom frontends, not sure about regular pause menu) navigation keys on keyboard if they were disabled using the native below.
---
---To disable the keys, use [`0xEC9264727EEC0F28`](#\_0xEC9264727EEC0F28).
function ReleaseControlOfFrontend() end

---@deprecated
N_0x14621bb1df14e2b2 = ReleaseControlOfFrontend

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE9F6FFE837354DD4)  
---This native does not have an official description.
---@param name string
---@return boolean
function ReleaseNamedRendertarget(name) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2916A928514C9827)  
---Forces the map menu to reload.
function ReloadMapMenu() end

---@deprecated
N_0x2916a928514c9827 = ReloadMapMenu

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x86A652570E5F25DD)  
---Removes the blip from your map.
---
---**Note:** This function only works on the script that created the blip, if you wish to remove blips created by other scripts, see [`SET_THIS_SCRIPT_CAN_REMOVE_BLIPS_CREATED_BY_ANY_SCRIPT`](#\_0xB98236CAAECEF897).
---@param blip? integer
---@return integer
function RemoveBlip(blip) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x31698AA80E0223F8)  
---Removes the gamer tag associated with the provided ID. This does not happen instantly. Use [IS_MP_GAMER_TAG_FREE](#\_0x595B5178E412E199) to determine when the ID is free for reuse.
---@param gamerTagId integer
function RemoveMpGamerTag(gamerTagId) end

---@deprecated
N_0x31698aa80e0223f8 = RemoveMpGamerTag

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC7C6789AA1CFEDD0)  
---This native does not have an official description.
function RemoveMultiplayerBankCash() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x968F270E39141ECA)  
---```
---Removes multiplayer cash hud each frame  
---```
function RemoveMultiplayerHudCash() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x95CF81BD06EE1887)  
---This native does not have an official description.
function RemoveMultiplayerWalletCash() end

---@deprecated
N_0x95cf81bd06ee1887 = RemoveMultiplayerWalletCash

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6EF54AB721DC6242)  
---This native does not have an official description.
function RemoveWarningMessageListItems() end

---@deprecated
N_0x6ef54ab721dc6242 = RemoveWarningMessageListItems

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1CCC708F0F850613)  
---Changes the hud color at a given index (hudColorIndex) by another one (hudColorIndex2).
---
---HUD colors can be found [here](https://docs.fivem.net/docs/game-references/hud-colors/)
---@param hudColorIndex integer
---@param hudColorIndex2 integer
function ReplaceHudColour(hudColorIndex, hudColorIndex2) end

---@deprecated
N_0x1ccc708f0f850613 = ReplaceHudColour
---@deprecated
SetHudColoursSwitch = ReplaceHudColour

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF314CF4F0211894E)  
---Hud colors can be found [here](https://docs.fivem.net/docs/game-references/hud-colors/)
---@param hudColorIndex integer
---@param r integer
---@param g integer
---@param b integer
---@param a integer
function ReplaceHudColourWithRgba(hudColorIndex, r, g, b, a) end

---@deprecated
N_0xf314cf4f0211894e = ReplaceHudColourWithRgba
---@deprecated
SetHudColour = ReplaceHudColourWithRgba

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x71A78003C8E71424)  
---```
---Request a gxt into the passed slot.  
---```
---@param gxt string
---@param slot integer
function RequestAdditionalText(gxt, slot) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6009F9F1AE90D8A6)  
---This native does not have an official description.
---@param gxt string
---@param slot integer
function RequestAdditionalTextForDlc(gxt, slot) end

---@deprecated
RequestAdditionalText_2 = RequestAdditionalTextForDlc

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB99C4E4D9499DF29)  
---This native does not have an official description.
---@param flagIndex integer
function ResetGlobalActionscriptFlag(flagIndex) end

---@deprecated
N_0xb99c4e4d9499df29 = ResetGlobalActionscriptFlag

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x450930E616475D0D)  
---This native does not have an official description.
---@param id integer
function ResetHudComponentValues(id) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x12782CE0A636E9F0)  
---This native does not have an official description.
function ResetReticuleValues() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x10706DC6AD2D49C0)  
---Changes the current frontend menu to the desired frontend menu version.
---@param menuHash integer | string
---@param highlightedTab integer
function RestartFrontendMenu(menuHash, highlightedTab) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9969599CCFF5D85E)  
---This native does not have an official description.
---@param value number
---@param maxValue number
function SetAbilityBarValue(value, maxValue) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1DFEDD15019315A9)  
---```
---NativeDB Introduced: v1493
---```
---@param visible boolean
function SetAbilityBarVisibilityInMultiplayer(visible) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x889329C80FE5963C)  
---```
---NativeDB Introduced: v1868
---```
---@param toggle boolean
function SetAllowAbilityBarInMultiplayer(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x577599CCED639CA2)  
---**NOTE:** This must be called before you open the text input box.
---@param allow boolean
function SetAllowCommaOnTextInput(allow) end

---@deprecated
N_0x577599cced639ca2 = SetAllowCommaOnTextInput

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x231C8F89D0539D8F)  
---Toggles the big minimap state like in GTA:Online.
---
---To get the current state of the minimap, use [`IS_BIGMAP_ACTIVE`](#\_0xFFF65C63).
---@param toggleBigMap boolean
---@param showFullMap boolean
function SetBigmapActive(toggleBigMap, showFullMap) end

---@deprecated
SetRadarBigmapEnabled = SetBigmapActive

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x45FF974EEE1C8734)  
---```
---Sets alpha-channel for blip color.
---Example:
---Blip blip = HUD::ADD_BLIP_FOR_ENTITY(entity);
---HUD::SET_BLIP_COLOUR(blip , 3);
---HUD::SET_BLIP_ALPHA(blip , 64);
---```
---@param blip integer
---@param alpha integer
function SetBlipAlpha(blip, alpha) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6F6F290102C02AB4)  
---Allows the user to set a blip as friendly or enemy based on the toggle.
---@param blip integer
---@param toggle boolean
function SetBlipAsFriendly(blip, toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x24AC0137444F9FD5)  
---This native does not have an official description.
---@param blip integer
---@param toggle boolean
function SetBlipAsMissionCreatorBlip(blip, toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBE8BE4FE60E27B72)  
---Sets whether or not the specified blip should only be displayed when nearby, or on the minimap.
---@param blip integer
---@param toggle boolean
function SetBlipAsShortRange(blip, toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB203913733F27884)  
---This native does not have an official description.
---@param blip integer
---@param toggle boolean
function SetBlipBright(blip, toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x234CDD44D996FD9A)  
---Examples result:
---
---![](https://i.imgur.com/8MrVdmB.png)
---
---**index:**
---
---```
---1 = No distance shown in legend
---2 = Distance shown in legend
---7 = "Other Players" category, also shows distance in legend
---10 = "Property" category
---11 = "Owned Property" category
---12 - 133 = Custom named categories
---134 - 254 = Custom unnamed categories
---```
---
---`index` wraps around after 255.
---
---Blips with categories `7`, `10`, `11` or `12 - 254` (custom categories) will all show under the specific categories listing in the map legend, regardless of sprite or name.
---
---**Legend entries**
---
---| index | Legend entry | Label |
---| --- | --- | --- |
---| 7 | Other Players | `BLIP_OTHPLYR` |
---| 10 | Property | `BLIP_PROPCAT` |
---| 11 | Owned Property | `BLIP_APARTCAT` |
---| 12 - 133 | Custom categories (Named) | `BLIP_CAT_` + `index` |
---| 134 - 254 | Custom categories (Unnamed) | `-` |
---@param blip integer
---@param index integer
function SetBlipCategory(blip, index) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x03D7FB09E75D6B7E)  
---This native does not have an official description.
---@param blip integer
---@param color integer
function SetBlipColour(blip, color) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xAE2AF67E9D9AF65D)  
---This native does not have an official description.
---@param blip integer
---@param posX number
---@param posY number
---@param posZ number
function SetBlipCoords(blip, posX, posY, posZ) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9029B2F3DA924928)  
---**displayId Behaviour**
---
---| display ID 	| Behaviour                                                   	|
---|------------	|-------------------------------------------------------------	|
---| 0          	| Doesn't show up, ever, anywhere.                            	|
---| 1          	| Doesn't show up, ever, anywhere.                            	|
---| 2          	| Shows on both main map and minimap. (Selectable on map)     	|
---| 3          	| Shows on main map only. (Selectable on map)                 	|
---| 4          	| Shows on main map only. (Selectable on map)                 	|
---| 5          	| Shows on minimap only.                                      	|
---| 6          	| Shows on both main map and minimap. (Selectable on map)     	|
---| 7          	| Doesn't show up, ever, anywhere.                            	|
---| 8          	| Shows on both main map and minimap. (Not selectable on map) 	|
---| 9          	| Shows on minimap only.                                      	|
---| 10         	| Shows on both main map and minimap. (Not selectable on map) 	|
---
---Anything higher than 10 seems to be exactly the same as 10.
---
---Rockstar seem to only use 0, 2, 3, 4, 5 and 8 in the decompiled scripts.
---@param blip integer
---@param displayId integer
function SetBlipDisplay(blip, displayId) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC4278F70131BAA6D)  
---```
---Must be toggled before being queued for animation
---```
---@param blip integer
---@param toggle boolean
function SetBlipDisplayIndicatorOnBlip(blip, toggle) end

---@deprecated
N_0xc4278f70131baa6d = SetBlipDisplayIndicatorOnBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2AEE8F8390D2298C)  
---This native does not have an official description.
---@param blip integer
---@param opacity integer
---@param duration integer
function SetBlipFade(blip, opacity, duration) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xAA51DB313C010A7E)  
---Sets the interval in milliseconds before flashing the blip.
---@param blip integer
---@param interval integer
function SetBlipFlashInterval(blip, interval) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD3CD6FD297AE87CC)  
---Flashes blip for time in milliseconds before stopping.
---@param blip integer
---@param duration integer
function SetBlipFlashTimer(blip, duration) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB14552383D39CE3E)  
---This native does not have an official description.
---@param blip integer
---@param toggle boolean
function SetBlipFlashes(blip, toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2E8D9498C56DD0D1)  
---This native does not have an official description.
---@param blip integer
---@param toggle boolean
function SetBlipFlashesAlternate(blip, toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x54318C915D27E4CE)  
---This native does not have an official description.
---@param blip integer
---@param toggle boolean
function SetBlipHiddenOnLegend(blip, toggle) end

---@deprecated
N_0x54318c915d27e4ce = SetBlipHiddenOnLegend

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE2590BC29220CEBB)  
---This native does not have an official description.
---@param blip integer
---@param toggle boolean
function SetBlipHighDetail(blip, toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xEAA0FFE120D92784)  
---```
---Doesn't work if the label text of gxtEntry is >= 80.  
---```
---@param blip integer
---@param gxtEntry string
function SetBlipNameFromTextFile(blip, gxtEntry) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x127DE7B20C60A6A3)  
---This native does not have an official description.
---@param blip integer
---@param player integer
function SetBlipNameToPlayerName(blip, player) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xAE9FC9EF6A9FAC79)  
---```
---See this topic for more details : gtaforums.com/topic/717612-v-scriptnative-documentation-and-research/page-35?p=1069477935  
---```
---@param blip integer
---@param priority integer
function SetBlipPriority(blip, priority) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF87683CDF73C3F6E)  
---```
---After some testing, looks like you need to use CEIL() on the rotation (vehicle/ped heading) before using it there.
---```
---@param blip integer
---@param rotation integer
function SetBlipRotation(blip, rotation) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4F7D8A9BFB0B43E9)  
---```
---Enable / disable showing route for the Blip-object.  
---```
---@param blip integer
---@param enabled boolean
function SetBlipRoute(blip, enabled) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x837155CD2F63DA09)  
---This native does not have an official description.
---@param blip integer
---@param colour integer
function SetBlipRouteColour(blip, colour) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD38744167B2FA257)  
---This native does not have an official description.
---@param blip integer
---@param scale number
function SetBlipScale(blip, scale) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCD6524439909C979)  
---Preview:
---![](https://i.imgur.com/jH2JMUl.png)
---
---```
---NativeDB Introduced: v1734
---```
---@param blip integer
---@param xScale number
---@param yScale number
function SetBlipScaleTransformation(blip, xScale, yScale) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x14892474891E09EB)  
---This native does not have an official description.
---@param blip integer
---@param r integer
---@param g integer
---@param b integer
function SetBlipSecondaryColour(blip, r, g, b) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x13127EC3665E8EE1)  
---```
---NativeDB Added Parameter 3: Any p2
---```
---@param blip integer
---@param toggle boolean
function SetBlipShowCone(blip, toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2B6D467DAB714E8D)  
---```
---Makes a blip go small when off the minimap.
---SET_BLIP_AS_*
---```
---@param blip integer
---@param toggle boolean
function SetBlipShrink(blip, toggle) end

---@deprecated
N_0x2b6d467dab714e8d = SetBlipShrink

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDF735600A4696DAF)  
---Sets the displayed sprite for a specific blip.
---
---There's a [list of sprites](https://docs.fivem.net/docs/game-references/blips/) on the FiveM documentation site.
---@param blip integer
---@param spriteId integer
function SetBlipSprite(blip, spriteId) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA8B6AFDAC320AC87)  
---```
---Does not require whole number/integer rotations.
---```
---@param blip integer
---@param heading number
function SetBlipSquaredRotation(blip, heading) end

---@deprecated
N_0xa8b6afdac320ac87 = SetBlipSquaredRotation

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x39BBF623FC803EAC)  
---This native does not have an official description.
---@param hudColor integer
function SetColourOfNextTextComponent(hudColor) end

---@deprecated
N_0x39bbf623fc803eac = SetColourOfNextTextComponent
---@deprecated
SetNotificationColorNext = SetColourOfNextTextComponent

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2ACCB195F3CCD9DE)  
---Set a custom color for the MP HUD, providing a way to customize the HUD's appearance similar to character color changes in MP.
---
---```cpp
---enum eHudColours {
---    HUD_COLOUR_PURE_WHITE = 0,
---    HUD_COLOUR_WHITE = 1,
---    HUD_COLOUR_BLACK = 2,
---    HUD_COLOUR_GREY = 3,
---    HUD_COLOUR_GREYLIGHT = 4,
---    HUD_COLOUR_GREYDARK = 5,
---    HUD_COLOUR_RED = 6,
---    HUD_COLOUR_REDLIGHT = 7,
---    HUD_COLOUR_REDDARK = 8,
---    HUD_COLOUR_BLUE = 9,
---    HUD_COLOUR_BLUELIGHT = 10,
---    HUD_COLOUR_BLUEDARK = 11,
---    HUD_COLOUR_YELLOW = 12,
---    HUD_COLOUR_YELLOWLIGHT = 13,
---    HUD_COLOUR_YELLOWDARK = 14,
---    HUD_COLOUR_ORANGE = 15,
---    HUD_COLOUR_ORANGELIGHT = 16,
---    HUD_COLOUR_ORANGEDARK = 17,
---    HUD_COLOUR_GREEN = 18,
---    HUD_COLOUR_GREENLIGHT = 19,
---    HUD_COLOUR_GREENDARK = 20,
---    HUD_COLOUR_PURPLE = 21,
---    HUD_COLOUR_PURPLELIGHT = 22,
---    HUD_COLOUR_PURPLEDARK = 23,
---    HUD_COLOUR_PINK = 24,
---    HUD_COLOUR_STAR = 25,
---    HUD_COLOUR_STARLIGHT = 26,
---    HUD_COLOUR_STARDARK = 27,
---    HUD_COLOUR_NET_PLAYER1 = 28,
---    HUD_COLOUR_NET_PLAYER2 = 29,
---    HUD_COLOUR_NET_PLAYER3 = 30,
---    HUD_COLOUR_NET_PLAYER4 = 31,
---    HUD_COLOUR_NET_PLAYER5 = 32,
---    HUD_COLOUR_NET_PLAYER6 = 33,
---    HUD_COLOUR_NET_PLAYER7 = 34,
---    HUD_COLOUR_NET_PLAYER8 = 35,
---    HUD_COLOUR_NET_PLAYER9 = 36,
---    HUD_COLOUR_NET_PLAYER10 = 37,
---    HUD_COLOUR_NET_PLAYER11 = 38,
---    HUD_COLOUR_NET_PLAYER12 = 39,
---    HUD_COLOUR_NET_PLAYER13 = 40,
---    HUD_COLOUR_NET_PLAYER14 = 41,
---    HUD_COLOUR_NET_PLAYER15 = 42,
---    HUD_COLOUR_NET_PLAYER16 = 43,
---    HUD_COLOUR_NET_PLAYER17 = 44,
---    HUD_COLOUR_NET_PLAYER18 = 45,
---    HUD_COLOUR_NET_PLAYER19 = 46,
---    HUD_COLOUR_NET_PLAYER20 = 47,
---    HUD_COLOUR_NET_PLAYER21 = 48,
---    HUD_COLOUR_NET_PLAYER22 = 49,
---    HUD_COLOUR_NET_PLAYER23 = 50,
---    HUD_COLOUR_NET_PLAYER24 = 51,
---    HUD_COLOUR_NET_PLAYER25 = 52,
---    HUD_COLOUR_NET_PLAYER26 = 53,
---    HUD_COLOUR_NET_PLAYER27 = 54,
---    HUD_COLOUR_NET_PLAYER28 = 55,
---    HUD_COLOUR_NET_PLAYER29 = 56,
---    HUD_COLOUR_NET_PLAYER30 = 57,
---    HUD_COLOUR_NET_PLAYER31 = 58,
---    HUD_COLOUR_NET_PLAYER32 = 59,
---    HUD_COLOUR_SIMPLEBLIP_DEFAULT = 60,
---    HUD_COLOUR_MENU_BLUE = 61,
---    HUD_COLOUR_MENU_GREY_LIGHT = 62,
---    HUD_COLOUR_MENU_BLUE_EXTRA_DARK = 63,
---    HUD_COLOUR_MENU_YELLOW = 64,
---    HUD_COLOUR_MENU_YELLOW_DARK = 65,
---    HUD_COLOUR_MENU_GREEN = 66,
---    HUD_COLOUR_MENU_GREY = 67,
---    HUD_COLOUR_MENU_GREY_DARK = 68,
---    HUD_COLOUR_MENU_HIGHLIGHT = 69,
---    HUD_COLOUR_MENU_STANDARD = 70,
---    HUD_COLOUR_MENU_DIMMED = 71,
---    HUD_COLOUR_MENU_EXTRA_DIMMED = 72,
---    HUD_COLOUR_BRIEF_TITLE = 73,
---    HUD_COLOUR_MID_GREY_MP = 74,
---    HUD_COLOUR_NET_PLAYER1_DARK = 75,
---    HUD_COLOUR_NET_PLAYER2_DARK = 76,
---    HUD_COLOUR_NET_PLAYER3_DARK = 77,
---    HUD_COLOUR_NET_PLAYER4_DARK = 78,
---    HUD_COLOUR_NET_PLAYER5_DARK = 79,
---    HUD_COLOUR_NET_PLAYER6_DARK = 80,
---    HUD_COLOUR_NET_PLAYER7_DARK = 81,
---    HUD_COLOUR_NET_PLAYER8_DARK = 82,
---    HUD_COLOUR_NET_PLAYER9_DARK = 83,
---    HUD_COLOUR_NET_PLAYER10_DARK = 84,
---    HUD_COLOUR_NET_PLAYER11_DARK = 85,
---    HUD_COLOUR_NET_PLAYER12_DARK = 86,
---    HUD_COLOUR_NET_PLAYER13_DARK = 87,
---    HUD_COLOUR_NET_PLAYER14_DARK = 88,
---    HUD_COLOUR_NET_PLAYER15_DARK = 89,
---    HUD_COLOUR_NET_PLAYER16_DARK = 90,
---    HUD_COLOUR_NET_PLAYER17_DARK = 91,
---    HUD_COLOUR_NET_PLAYER18_DARK = 92,
---    HUD_COLOUR_NET_PLAYER19_DARK = 93,
---    HUD_COLOUR_NET_PLAYER20_DARK = 94,
---    HUD_COLOUR_NET_PLAYER21_DARK = 95,
---    HUD_COLOUR_NET_PLAYER22_DARK = 96,
---    HUD_COLOUR_NET_PLAYER23_DARK = 97,
---    HUD_COLOUR_NET_PLAYER24_DARK = 98,
---    HUD_COLOUR_NET_PLAYER25_DARK = 99,
---    HUD_COLOUR_NET_PLAYER26_DARK = 100,
---    HUD_COLOUR_NET_PLAYER27_DARK = 101,
---    HUD_COLOUR_NET_PLAYER28_DARK = 102,
---    HUD_COLOUR_NET_PLAYER29_DARK = 103,
---    HUD_COLOUR_NET_PLAYER30_DARK = 104,
---    HUD_COLOUR_NET_PLAYER31_DARK = 105,
---    HUD_COLOUR_NET_PLAYER32_DARK = 106,
---    HUD_COLOUR_BRONZE = 107,
---    HUD_COLOUR_SILVER = 108,
---    HUD_COLOUR_GOLD = 109,
---    HUD_COLOUR_PLATINUM = 110,
---    HUD_COLOUR_GANG1 = 111,
---    HUD_COLOUR_GANG2 = 112,
---    HUD_COLOUR_GANG3 = 113,
---    HUD_COLOUR_GANG4 = 114,
---    HUD_COLOUR_SAME_CREW = 115,
---    HUD_COLOUR_FREEMODE = 116,
---    HUD_COLOUR_PAUSE_BG = 117,
---    HUD_COLOUR_FRIENDLY = 118,
---    HUD_COLOUR_ENEMY = 119,
---    HUD_COLOUR_LOCATION = 120,
---    HUD_COLOUR_PICKUP = 121,
---    HUD_COLOUR_PAUSE_SINGLEPLAYER = 122,
---    HUD_COLOUR_FREEMODE_DARK = 123,
---    HUD_COLOUR_INACTIVE_MISSION = 124,
---    HUD_COLOUR_DAMAGE = 125,
---    HUD_COLOUR_PINKLIGHT = 126,
---    HUD_COLOUR_PM_MITEM_HIGHLIGHT = 127,
---    HUD_COLOUR_SCRIPT_VARIABLE = 128,
---    HUD_COLOUR_YOGA = 129,
---    HUD_COLOUR_TENNIS = 130,
---    HUD_COLOUR_GOLF = 131,
---    HUD_COLOUR_SHOOTING_RANGE = 132,
---    HUD_COLOUR_FLIGHT_SCHOOL = 133,
---    HUD_COLOUR_NORTH_BLUE = 134,
---    HUD_COLOUR_SOCIAL_CLUB = 135,
---    HUD_COLOUR_PLATFORM_BLUE = 136,
---    HUD_COLOUR_PLATFORM_GREEN = 137,
---    HUD_COLOUR_PLATFORM_GREY = 138,
---    HUD_COLOUR_FACEBOOK_BLUE = 139,
---    HUD_COLOUR_INGAME_BG = 140,
---    HUD_COLOUR_DARTS = 141,
---    HUD_COLOUR_WAYPOINT = 142,
---    HUD_COLOUR_MICHAEL = 143,
---    HUD_COLOUR_FRANKLIN = 144,
---    HUD_COLOUR_TREVOR = 145,
---    HUD_COLOUR_GOLF_P1 = 146,
---    HUD_COLOUR_GOLF_P2 = 147,
---    HUD_COLOUR_GOLF_P3 = 148,
---    HUD_COLOUR_GOLF_P4 = 149,
---    HUD_COLOUR_WAYPOINTLIGHT = 150,
---    HUD_COLOUR_WAYPOINTDARK = 151,
---    HUD_COLOUR_PANEL_LIGHT = 152,
---    HUD_COLOUR_MICHAEL_DARK = 153,
---    HUD_COLOUR_FRANKLIN_DARK = 154,
---    HUD_COLOUR_TREVOR_DARK = 155,
---    HUD_COLOUR_OBJECTIVE_ROUTE = 156,
---    HUD_COLOUR_PAUSEMAP_TINT = 157,
---    HUD_COLOUR_PAUSE_DESELECT = 158,
---    HUD_COLOUR_PM_WEAPONS_PURCHASABLE = 159,
---    HUD_COLOUR_PM_WEAPONS_LOCKED = 160,
---    HUD_COLOUR_END_SCREEN_BG = 161,
---    HUD_COLOUR_CHOP = 162,
---    HUD_COLOUR_PAUSEMAP_TINT_HALF = 163,
---    HUD_COLOUR_NORTH_BLUE_OFFICIAL = 164,
---    HUD_COLOUR_SCRIPT_VARIABLE_2 = 165,
---    HUD_COLOUR_H = 166,
---    HUD_COLOUR_HDARK = 167,
---    HUD_COLOUR_T = 168,
---    HUD_COLOUR_TDARK = 169,
---    HUD_COLOUR_HSHARD = 170,
---    HUD_COLOUR_CONTROLLER_MICHAEL = 171 
---    HUD_COLOUR_CONTROLLER_FRANKLIN = 172 
---    HUD_COLOUR_CONTROLLER_TREVOR = 173 
---    HUD_COLOUR_CONTROLLER_CHOP = 174,
---    HUD_COLOUR_VIDEO_EDITOR_VIDEO = 175,
---    HUD_COLOUR_VIDEO_EDITOR_AUDIO = 176,
---    HUD_COLOUR_VIDEO_EDITOR_TEXT = 177,
---    HUD_COLOUR_HB_BLUE = 178,
---    HUD_COLOUR_HB_YELLOW = 179,
---    HUD_COLOUR_VIDEO_EDITOR_SCORE = 180,
---    HUD_COLOUR_VIDEO_EDITOR_AUDIO_FADEOUT = 181,
---    HUD_COLOUR_VIDEO_EDITOR_TEXT_FADEOUT = 182,
---    HUD_COLOUR_VIDEO_EDITOR_SCORE_FADEOUT = 183,
---    HUD_COLOUR_HEIST_BACKGROUND = 184,
---    HUD_COLOUR_VIDEO_EDITOR_AMBIENT = 185,
---    HUD_COLOUR_VIDEO_EDITOR_AMBIENT_FADEOUT = 186,
---    HUD_COLOUR_GANG_BOSS = 187,
---    HUD_COLOUR_GOON = 188,
---    HUD_COLOUR_BOSS = 189,
---    HUD_COLOUR_LOW_FLOW = 190,
---    HUD_COLOUR_LOW_FLOW_DARK = 191,
---    HUD_COLOUR_G1 = 192,
---    HUD_COLOUR_G2 = 193,
---    HUD_COLOUR_G3 = 194,
---    HUD_COLOUR_G4 = 195,
---    HUD_COLOUR_G5 = 196,
---    HUD_COLOUR_G6 = 197,
---    HUD_COLOUR_G7 = 198,
---    HUD_COLOUR_G8 = 199,
---    HUD_COLOUR_G9 = 200,
---    HUD_COLOUR_G10 = 201,
---    HUD_COLOUR_G11 = 202,
---    HUD_COLOUR_G12 = 203,
---    HUD_COLOUR_G13 = 204,
---    HUD_COLOUR_G14 = 205,
---    HUD_COLOUR_G15 = 206,
---    HUD_COLOUR_ADVERSARY = 207,
---    HUD_COLOUR_DEGEN_RED = 208,
---    HUD_COLOUR_DEGEN_YELLOW = 209,
---    HUD_COLOUR_DEGEN_GREEN = 210,
---    HUD_COLOUR_DEGEN_CYAN = 211,
---    HUD_COLOUR_DEGEN_BLUE = 212,
---    HUD_COLOUR_DEGEN_MAGENTA = 213,
---    HUD_COLOUR_STUNT_1 = 214,
---    HUD_COLOUR_STUNT_2 = 215,
---    HUD_COLOUR_SPECIAL_RACE_SERIES = 216 
---    HUD_COLOUR_SPECIAL_RACE_SERIES_DARK = 217,
---    HUD_COLOUR_CS = 218 
---    HUD_COLOUR_CS_DARK = 219,
---    HUD_COLOUR_TECH_GREEN = 220,
---    HUD_COLOUR_TECH_GREEN_DARK = 221,
---    HUD_COLOUR_TECH_RED = 222,
---    HUD_COLOUR_TECH_GREEN_VERY_DARK = 223,
---    HUD_COLOUR_PLACEHOLDER_01 = 224,
---    HUD_COLOUR_PLACEHOLDER_02 = 225,
---    HUD_COLOUR_PLACEHOLDER_03 = 226,
---    HUD_COLOUR_PLACEHOLDER_04 = 227,
---    HUD_COLOUR_PLACEHOLDER_05 = 228,
---    HUD_COLOUR_PLACEHOLDER_06 = 229,
---    HUD_COLOUR_PLACEHOLDER_07 = 230,
---    HUD_COLOUR_PLACEHOLDER_08 = 231,
---    HUD_COLOUR_PLACEHOLDER_09 = 232,
---    HUD_COLOUR_PLACEHOLDER_10 = 233,
---    HUD_COLOUR_JUNK_ENERGY = 234
---};
---```
---
---```
---NativeDB Introduced: 2545
---```
---@param hudColorId integer
function SetCustomMpHudColor(hudColorId) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2632482FD6B9AB87)  
---```
---SET_*
---```
function SetDirectorModeClearTriggeredFlag() end

---@deprecated
N_0x2632482fd6b9ab87 = SetDirectorModeClearTriggeredFlag

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x77E2DD177910E1CF)  
---Overrides the position of the main player blip for the current frame.
---@param x number
---@param y number
function SetFakePausemapPlayerPositionThisFrame(x, y) end

---@deprecated
N_0x77e2dd177910e1cf = SetFakePausemapPlayerPositionThisFrame
---@deprecated
SetPlayerBlipPositionThisFrame = SetFakePausemapPlayerPositionThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7679CC1BCEBE3D4C)  
---This native does not have an official description.
---@param hudIndex integer
---@param x number
---@param y number
function SetFloatingHelpTextScreenPosition(hudIndex, x, y) end

---@deprecated
N_0x7679cc1bcebe3d4c = SetFloatingHelpTextScreenPosition

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x788E7FD431BD67F1)  
---### Arrow Positions
---
---*   0 = Off / No arrow
---*   1 = Top
---*   2 = Left
---*   3 = Bottom
---*   4 = Right
---
---### Note
---
---Any numeric value greater than 4 will result in a right arrow (Index 4)
---
---### Important
---
---Needs to be called every frame
---
---![Preview of the provided example code](https://forum.cfx.re/uploads/default/original/4X/7/f/3/7f319bc93c3a00b8829bd4ac8dddc235fbf3a9ef.png)
---@param hudIndex integer
---@param style integer
---@param hudColor integer
---@param alpha integer
---@param arrowPosition integer
---@param boxOffset integer
function SetFloatingHelpTextStyle(hudIndex, style, hudColor, alpha, arrowPosition, boxOffset) end

---@deprecated
N_0x788e7fd431bd67f1 = SetFloatingHelpTextStyle

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB094BC1DB4018240)  
---This native does not have an official description.
---@param hudIndex integer
---@param entity integer
---@param offsetX number
---@param offsetY number
function SetFloatingHelpTextToEntity(hudIndex, entity, offsetX, offsetY) end

---@deprecated
N_0xb094bc1db4018240 = SetFloatingHelpTextToEntity

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x784BA7E0ECEB4178)  
---This native does not have an official description.
---@param hudIndex integer
---@param x number
---@param y number
---@param z number
function SetFloatingHelpTextWorldPosition(hudIndex, x, y, z) end

---@deprecated
N_0x784ba7e0eceb4178 = SetFloatingHelpTextWorldPosition

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x745711A75AB09277)  
---This native does not have an official description.
---@param active boolean
function SetFrontendActive(active) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x900086F371220B6F)  
---This native does not have an official description.
---@param toggle boolean
---@param radarThickness integer
---@param mapThickness integer
function SetGpsCustomRouteRender(toggle, radarThickness, mapThickness) end

---@deprecated
N_0x900086f371220b6f = SetGpsCustomRouteRender

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5B440763A4C8D15B)  
---```
---Only the script that originally called SET_GPS_FLAGS can set them again. Another script cannot set the flags, until the first script that called it has called CLEAR_GPS_FLAGS.
---Doesn't seem like the flags are actually read by the game at all.
---```
---@param p0 integer
---@param p1 number
function SetGpsFlags(p0, p1) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x320D0E0D936A0E9B)  
---This native does not have an official description.
---@param toggle boolean
function SetGpsFlashes(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3DDA37128DD1ACA8)  
---This native does not have an official description.
---@param toggle boolean
function SetGpsMultiRouteRender(toggle) end

---@deprecated
N_0x3dda37128dd1aca8 = SetGpsMultiRouteRender

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3F5CC444DCAAA8F2)  
---This native does not have an official description.
---@param health integer
---@param capacity integer
---@param wasAdded boolean
function SetHealthHudDisplayValues(health, capacity, wasAdded) end

---@deprecated
N_0x3f5cc444dcaaa8f2 = SetHealthHudDisplayValues

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB9C362BABECDDC7A)  
---This native does not have an official description.
---@param style integer
---@param hudColor integer
---@param alpha integer
---@param p3 integer
---@param p4 integer
function SetHelpMessageTextStyle(style, hudColor, alpha, p3, p4) end

---@deprecated
N_0xb9c362babecddc7a = SetHelpMessageTextStyle

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xAABB1F56E2A17CED)  
---This native does not have an official description.
---@param id integer
---@param x number
---@param y number
function SetHudComponentPosition(id, x, y) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7EC8ABA5E74B3D7A)  
---```
---NativeDB Introduced: v2372
---```
---@param toggle boolean
function SetInteriorZoomLevelDecreased(toggle) end

---@deprecated
N_0x7ec8aba5e74b3d7a = SetInteriorZoomLevelDecreased

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x504DFE62A1692296)  
---```
---NativeDB Introduced: v1493
---```
---@param toggle boolean
function SetInteriorZoomLevelIncreased(toggle) end

---@deprecated
N_0x504dfe62a1692296 = SetInteriorZoomLevelIncreased

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7B21E0BB01E8224A)  
---This native does not have an official description.
---@param color integer
function SetMainPlayerBlipColour(color) end

---@deprecated
N_0x7b21e0bb01e8224a = SetMainPlayerBlipColour

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x06A320535F5F0248)  
---This native does not have an official description.
---@param maximumValue integer
function SetMaxArmourHudDisplay(maximumValue) end

---@deprecated
N_0x06a320535f5f0248 = SetMaxArmourHudDisplay

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x975D66A0BC17064C)  
---This native does not have an official description.
---@param maximumValue integer
function SetMaxHealthHudDisplay(maximumValue) end

---@deprecated
N_0x975d66a0bc17064c = SetMaxHealthHudDisplay

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD201F3FF917A506D)  
---```
---Argument must be 0.0f or above 38.0f, or it will be ignored.  
---```
---
---```
---NativeDB Added Parameter 3: Any p2
---```
---@param altitude number
---@param p1 boolean
function SetMinimapAltitudeIndicatorLevel(altitude, p1) end

---@deprecated
SetMinimapAttitudeIndicatorLevel = SetMinimapAltitudeIndicatorLevel

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x58FADDED207897DC)  
---This native does not have an official description.
---@param toggle boolean
function SetMinimapBlockWaypoint(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x75A9A10948D1DEA6)  
---This native is used to colorize/toggle certain map components like the army base.
---
---Component IDs 6 through 14 are used by the freemode event King of the Castle in GTA Online.
---
---### An incomplete list of component IDs:
---
---*   **0**: Los Santos International Airport yellow runway markers
---*   **1**: Sandy Shores Airfield yellow runway markers
---*   **2**: McKenzie Field yellow runway markers
---*   **6**: Vespucci Beach lifeguard building
---*   **7**: Top level zone of Alien Camp (Hippy Camp)
---*   **8**: Paleto Bay fire station drill tower
---*   **9** Land Act Dam tower
---*   **10** Pala Springs Aerial Tramway
---*   **11** Galileo Observatory power unit
---*   **12** Small zone (empty "interior") near Central Los Santos Medical Center
---*   **13** Richman Mansion grotto
---*   **14** 2 Alien Camp (Hippy Camp) circles
---*   **15** Fort Zancudo
---@param componentID integer
---@param toggle boolean
---@param hudColor integer
---@return integer
function SetMinimapComponent(componentID, toggle, hudColor) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0923DBF87DFF735E)  
---This native does not have an official description.
---@param x number
---@param y number
---@param z number
function SetMinimapFowRevealCoordinate(x, y, z) end

---@deprecated
N_0x0923dbf87dff735e = SetMinimapFowRevealCoordinate

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x71BDB63DBAF8DA59)  
---Not much is known so far on what it does *exactly*.
---All I know for sure is that it draws the specified hole ID on the pause menu map as well as on the mini-map/radar. This native also seems to change some other things related to the pause menu map's behaviour, for example: you can no longer set waypoints, the pause menu map starts up in a 'zoomed in' state. This native does not need to be executed every tick.
---
---You need to center the minimap manually as well as change/lock it's zoom and angle in order for it to appear correctly on the minimap.
---You'll also need to use the `GOLF` scaleform in order to get the correct minmap border to show up.
---
---Use [`SET_MINIMAP_GOLF_COURSE_OFF()`](#\_0x35EDD5B2E3FF01C0) to reset the map when you no longer want to display any golf holes (you still need to unlock zoom, position and angle of the radar manually after calling this).
---@param hole integer
function SetMinimapGolfCourse(hole) end

---@deprecated
N_0x71bdb63dbaf8da59 = SetMinimapGolfCourse

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x35EDD5B2E3FF01C0)  
---This native does not have an official description.
function SetMinimapGolfCourseOff() end

---@deprecated
N_0x35edd5b2e3ff01c0 = SetMinimapGolfCourseOff

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF8DEE0A5600CBB93)  
---```
---If true, the entire map will be revealed.
---```
---@param toggle boolean
function SetMinimapHideFow(toggle) end

---@deprecated
N_0xf8dee0a5600cbb93 = SetMinimapHideFow
---@deprecated
SetMinimapRevealed = SetMinimapHideFow

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9133955F1A2DA957)  
---```
---Toggles the North Yankton map
---```
---@param toggle boolean
function SetMinimapInPrologue(toggle) end

---@deprecated
SetDrawMapVisible = SetMinimapInPrologue
---@deprecated
SetNorthYanktonMap = SetMinimapInPrologue

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1A5CD7752DD28CD3)  
---This native does not have an official description.
---@param toggle boolean
---@param ped integer
function SetMinimapInSpectatorMode(toggle, ped) end

---@deprecated
KeyHudColour = SetMinimapInSpectatorMode

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6B50FC8749632EC1)  
---Enables or disables the sonar sweep animation on the minimap.
---
---```
---NativeDB Introduced: v2189
---```
---@param toggle boolean
function SetMinimapSonarSweep(toggle) end

---@deprecated
SetMinimapSonarEnabled = SetMinimapSonarSweep

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5F28ECF5FC84772F)  
---This native does not have an official description.
---@param p0 boolean
---@param name string
function SetMissionName(p0, name) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE45087D85F468BC2)  
---This native does not have an official description.
---@param p0 boolean
---@param name string
function SetMissionName_2(p0, name) end

---@deprecated
N_0xe45087d85f468bc2 = SetMissionName_2

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8DB8CFFD58B62552)  
---Changes the mouse style.
---
---```cpp
---enum eMousePointerStyle {
---	ARROW = 1,
---	ARROW_DIMMED = 2,
---	HAND_OPEN = 3,
---	HAND_GRAB = 4,
---	HAND_MIDDLE_FINGER = 5,
---	ARROW_LEFT = 6,
---	ARROW_RIGHT = 7,
---	ARROW_UP = 8,
---	ARROW_DOWN = 9,
---	ARROW_TRIMMING = 10,
---	ARROW_PLUS = 11,
---	ARROW_MINUS = 12
---};
---```
---@param style integer
function SetMouseCursorStyle(style) end

---@deprecated
N_0x8db8cffd58b62552 = SetMouseCursorStyle
---@deprecated
SetCursorSprite = SetMouseCursorStyle
---@deprecated
SetMouseCursorSprite = SetMouseCursorStyle

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xAAE7CE1D63167423)  
---Sets the mouse pointer to be active on current frame.
function SetMouseCursorThisFrame() end

---@deprecated
ShowCursorThisFrame = SetMouseCursorThisFrame
---@deprecated
SetMouseCursorActiveThisFrame = SetMouseCursorThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x98215325A695E78A)  
---Toggles the visibility of the cursor. Do note that if the game loses focus and then regains it, the cursor will become visible again.
---@param isVisible boolean
function SetMouseCursorVisible(isVisible) end

---@deprecated
N_0x98215325a695e78a = SetMouseCursorVisible
---@deprecated
SetMouseCursorVisibleInMenus = SetMouseCursorVisible

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD48FE545CD46F857)  
---```
---Sets flag's sprite transparency. 0-255.  
---```
---@param gamerTagId integer
---@param component integer
---@param alpha integer
function SetMpGamerTagAlpha(gamerTagId, component, alpha) end

---@deprecated
N_0xd48fe545cd46f857 = SetMpGamerTagAlpha

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7B7723747CCB55B6)  
---This native does not have an official description.
---@param gamerTagId integer
---@param string string
function SetMpGamerTagBigText(gamerTagId, string) end

---@deprecated
N_0x7b7723747ccb55b6 = SetMpGamerTagBigText
---@deprecated
SetMpGamerTagChatting = SetMpGamerTagBigText

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x613ED644950626AE)  
---Sets a gamer tag's component colour
---@param gamerTagId integer
---@param component integer
---@param hudColorIndex integer
function SetMpGamerTagColour(gamerTagId, component, hudColorIndex) end

---@deprecated
N_0x613ed644950626ae = SetMpGamerTagColour

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD29EC58C2F6B5014)  
---By default, the player health value shown by a gamer tag's health bar is synchronised with the health of the ped it is attached to.
---This native disables that behaviour, allowing [`_SET_MP_GAMER_TAG_OVERRIDE_PLAYER_HEALTH`](#\_0x1563FE35E9928E67) to have an effect.
---@param gamerTagId integer
---@param toggle boolean
function SetMpGamerTagDisablePlayerHealthSync(gamerTagId, toggle) end

---@deprecated
N_0xd29ec58c2f6b5014 = SetMpGamerTagDisablePlayerHealthSync
---@deprecated
SetMpGamerHealthBarDisplay = SetMpGamerTagDisablePlayerHealthSync

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3158C77A7E888AB4)  
---Should be enabled as component (2). Has 0 alpha by default.
---@param gamerTagId integer
---@param hudColorIndex integer
function SetMpGamerTagHealthBarColour(gamerTagId, hudColorIndex) end

---@deprecated
N_0x3158c77a7e888ab4 = SetMpGamerTagHealthBarColour
---@deprecated
SetMpGamerTagHealthBarColor = SetMpGamerTagHealthBarColour

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9C16459B2324B2CF)  
---```
---displays wanted star above head  
---```
---@param gamerTagId integer
---@param count integer
function SetMpGamerTagMpBagLargeCount(gamerTagId, count) end

---@deprecated
N_0x9b9aa95688f78dd3 = SetMpGamerTagMpBagLargeCount
---@deprecated
SetMpGamerTagUnk = SetMpGamerTagMpBagLargeCount

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDEA2B8283BAA3944)  
---This native does not have an official description.
---@param gamerTagId integer
---@param string string
function SetMpGamerTagName(gamerTagId, string) end

---@deprecated
N_0xdea2b8283baa3944 = SetMpGamerTagName

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1563FE35E9928E67)  
---Manually sets the player health value for a gamer tag, using the maximum health to calculate what percentage of the bar should be filled.
---Has no effect unless [\_SET_MP_GAMER_TAG_DISABLE_PLAYER_HEALTH_SYNC](#\_0xD29EC58C2F6B5014) has been called prior to disable synchronisation with the attached ped.
---@param gamerTagId integer
---@param health integer
---@param maximumHealth integer
function SetMpGamerTagOverridePlayerHealth(gamerTagId, health, maximumHealth) end

---@deprecated
N_0x1563fe35e9928e67 = SetMpGamerTagOverridePlayerHealth
---@deprecated
SetMpGamerHealthBarMax = SetMpGamerTagOverridePlayerHealth

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA67F9C46D612B6F1)  
---Sets the health bar of a gamer tag to show the health of the last (or current) vehicle of the ped the gamer tag is attached to.
---The vehicle health value is stored separate from the player health and using it won't clear any player health overrides.
---@param gamerTagId integer
---@param toggle boolean
function SetMpGamerTagUseVehicleHealth(gamerTagId, toggle) end

---@deprecated
N_0xa67f9c46d612b6f1 = SetMpGamerTagUseVehicleHealth
---@deprecated
SetMpGamerTagIcons = SetMpGamerTagUseVehicleHealth

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x63BB75ABEDC1F6A0)  
---```cpp
---enum eMpGamerTagComponent
---{
---	MP_TAG_GAMER_NAME = 0,
---	MP_TAG_CREW_TAG = 1,
---	MP_TAG_HEALTH_ARMOUR = 2,
---	MP_TAG_BIG_TEXT = 3,
---	MP_TAG_AUDIO_ICON = 4,
---	MP_TAG_USING_MENU = 5,
---	MP_TAG_PASSIVE_MODE = 6,
---	MP_TAG_WANTED_STARS = 7,
---	MP_TAG_DRIVER = 8,
---	MP_TAG_CO_DRIVER = 9,
---	MP_TAG_TAGGED = 10,
---	MP_TAG_GAMER_NAME_NEARBY = 11,
---	MP_TAG_ARROW = 12,
---	MP_TAG_PACKAGES = 13,
---	MP_TAG_INV_IF_PED_FOLLOWING = 14,
---	MP_TAG_RANK_TEXT = 15,
---	MP_TAG_TYPING = 16,
---	MP_TAG_BAG_LARGE = 17,
---	MP_TAG_ARROW = 18,
---	MP_TAG_GANG_CEO = 19,
---	MP_TAG_GANG_BIKER = 20,
---	MP_TAG_BIKER_ARROW = 21,
---	MP_TAG_MC_ROLE_PRESIDENT = 22,
---	MP_TAG_MC_ROLE_VICE_PRESIDENT = 23,
---	MP_TAG_MC_ROLE_ROAD_CAPTAIN = 24,
---	MP_TAG_MC_ROLE_SARGEANT = 25,
---	MP_TAG_MC_ROLE_ENFORCER = 26,
---	MP_TAG_MC_ROLE_PROSPECT = 27,
---	MP_TAG_TRANSMITTER = 28,
---	MP_TAG_BOMB = 29
---};
---```
---
---```
---NativeDB Added Parameter 4: Any p3
---```
---@param gamerTagId integer
---@param component integer
---@param toggle boolean
function SetMpGamerTagVisibility(gamerTagId, component, toggle) end

---@deprecated
N_0x63bb75abedc1f6a0 = SetMpGamerTagVisibility

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xEE76FF7E6A0166B0)  
---Sets the visibility of all components of the gamer tag to the specified value.
---@param gamerTagId integer
---@param toggle boolean
function SetMpGamerTagVisibilityAll(gamerTagId, toggle) end

---@deprecated
N_0xee76ff7e6a0166b0 = SetMpGamerTagVisibilityAll
---@deprecated
SetMpGamerTag_ = SetMpGamerTagVisibilityAll
---@deprecated
SetMpGamerTag = SetMpGamerTagVisibilityAll
---@deprecated
SetMpGamerTagEnabled = SetMpGamerTagVisibilityAll

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCF228E2AA03099C3)  
---```
---displays wanted star above head  
---```
---@param gamerTagId integer
---@param wantedlvl integer
function SetMpGamerTagWantedLevel(gamerTagId, wantedlvl) end

---@deprecated
N_0xcf228e2aa03099c3 = SetMpGamerTagWantedLevel

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDD21B55DF695CD0A)  
---Preview:
---
---![](https://i.imgur.com/b7lU2nl.png)
---
---To change the bank balance use [`STAT_SET_INT`](#\_0xB3271D7AB655B441) with "BANK_BALANCE" to whatever value you need to.
function SetMultiplayerBankCash() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xFD1D220394BCB824)  
---**This native does absolutely nothing, just a nullsub**
---@param p0 integer
---@param p1 integer
function SetMultiplayerHudCash(p0, p1) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC2D15BEF167E27BC)  
---Preview:
---
---![](https://i.imgur.com/b7lU2nl.png)
---
---To change money value use [`STAT_SET_INT`](#\_0xB3271D7AB655B441) with "MP0\_WALLET_BALANCE" to whatever value you need to.
function SetMultiplayerWalletCash() end

---@deprecated
N_0xc2d15bef167e27bc = SetMultiplayerWalletCash

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xFE43368D2AA4F2FC)  
---This native does not have an official description.
---@param x number
---@param y number
function SetNewWaypoint(x, y) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDF47FC56C71569CF)  
---This native is deprecated.
---
---If you're looking to:
---
---*   Toggle the pause menu on, use [`ACTIVATE_FRONTEND_MENU`](#\_0xEF01D36B9C9D0C7B)
---*   Toggle the pause menu off, use [`SET_FRONTEND_ACTIVE`](#\_0x745711A75AB09277)
---*   Disable toggling the pause menu, use [`DISABLE_FRONTEND_THIS_FRAME`](#\_0x6D3465A73092F0E6)
---@param toggle boolean
function SetPauseMenuActive(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3CA6050692BC61B0)  
---Toggles the light state for the pause menu ped in frontend menus.
---
---This is used by R\* in combination with [`SET_PAUSE_MENU_PED_SLEEP_STATE`](#\_0xECF128344E9FF9F1) to toggle the "offline" or "online" state in the "friends" tab of the pause menu in GTA Online.
---
---Example:
---On: ![lights on](https://vespura.com/hi/i/2019-04-01\_16-09\_540ee\_1015.png)
---Off: ![lights off](https://vespura.com/hi/i/2019-04-01\_16-10\_8b5e7\_1016.png)
---@param state boolean
function SetPauseMenuPedLighting(state) end

---@deprecated
N_0x3ca6050692bc61b0 = SetPauseMenuPedLighting

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xECF128344E9FF9F1)  
---Toggles the pause menu ped sleep state for frontend menus.
---
---[Example GIF](https://vespura.com/hi/i/2019-04-01\_15-51\_8ed38\_1014.gif)
---@param state boolean
function SetPauseMenuPedSleepState(state) end

---@deprecated
N_0xecf128344e9ff9f1 = SetPauseMenuPedSleepState

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0C4BBF625CA98C4E)  
---```
---if "flag" is true, the AI blip will always be displayed for the specified ped, if it has an AI blip  
---If "flag" is false, the AI blip will only be displayed when the player is in combat with the specified ped, if it has an AI blip  
---```
---@param ped integer
---@param toggle boolean
function SetPedAiBlipForcedOn(ped, toggle) end

---@deprecated
N_0x0c4bbf625ca98c4e = SetPedAiBlipForcedOn
---@deprecated
IsAiBlipAlwaysShown = SetPedAiBlipForcedOn

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE52B8E7F85D39A08)  
---This native does not have an official description.
---@param ped integer
---@param gangId integer
function SetPedAiBlipGangId(ped, gangId) end

---@deprecated
N_0xe52b8e7f85d39a08 = SetPedAiBlipGangId
---@deprecated
SetAiBlipType = SetPedAiBlipGangId

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3EED80DFF7325CAA)  
---This native does not have an official description.
---@param ped integer
---@param toggle boolean
function SetPedAiBlipHasCone(ped, toggle) end

---@deprecated
HideSpecialAbilityLockonOperation = SetPedAiBlipHasCone

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x97C65887D4B37FA9)  
---This native does not have an official description.
---@param ped integer
---@param range number
function SetPedAiBlipNoticeRange(ped, range) end

---@deprecated
N_0x97c65887d4b37fa9 = SetPedAiBlipNoticeRange
---@deprecated
SetAiBlipMaxDistance = SetPedAiBlipNoticeRange

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xFCFACD0DB9D7A57D)  
---This native does not have an official description.
---@param ped integer
---@param spriteId integer
function SetPedAiBlipSprite(ped, spriteId) end

---@deprecated
N_0xfcfacd0db9d7a57d = SetPedAiBlipSprite

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD30C50DF888D58B5)  
---```
---This native turns on the AI blip on the specified ped. It also disappears automatically when the ped is too far or if the ped is dead. You don't need to control it with other natives.
---See gtaforums.com/topic/884370-native-research-ai-blips for further information.
---```
---@param ped integer
---@param hasCone boolean
function SetPedHasAiBlip(ped, hasCone) end

---@deprecated
N_0xd30c50df888d58b5 = SetPedHasAiBlip
---@deprecated
SetPedEnemyAiBlip = SetPedHasAiBlip
---@deprecated
SetPedAiBlip = SetPedHasAiBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB13DCB4C6FAAD238)  
---This native does not have an official description.
---@param ped integer
---@param hasCone boolean
---@param color integer
function SetPedHasAiBlipWithColor(ped, hasCone, color) end

---@deprecated
N_0xb13dcb4c6faad238 = SetPedHasAiBlipWithColor

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x808519373FD336A3)  
---```
---If toggle is true, hides special ability bar / character name in the pause menu
---If toggle is false, shows special ability bar / character name in the pause menu
---SET_PLAYER_*
---```
---@param toggle boolean
function SetPlayerIsInDirectorMode(toggle) end

---@deprecated
N_0x808519373fd336a3 = SetPlayerIsInDirectorMode
---@deprecated
SetDirectorMode = SetPlayerIsInDirectorMode

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x41350B4FC28E3941)  
---Doesn't seem to change anything visual and input-wise. Scripts use this in conjuction with the [`SHOW_WARNING_MESSAGE`](#\_0xAB58C27C2E6123C6) scaleform function.
---Example of a "Pause Menu Warning Screen":
---![](https://imgur.com/a/LJERmPC)
---@param isActive boolean
function SetPmWarningscreenActive(isActive) end

---@deprecated
N_0x41350b4fc28e3941 = SetPmWarningscreenActive

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1EAC5F91BCBC5073)  
---This native does not have an official description.
---@param toggle boolean
function SetRaceTrackRender(toggle) end

---@deprecated
N_0x1eac5f91bcbc5073 = SetRaceTrackRender

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE81B7D2A3DAB2D81)  
---This native does not have an official description.
function SetRadarAsExteriorThisFrame() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x59E727A1C9D3E31A)  
---```
---List of interior hashes: pastebin.com/1FUyXNqY  
---Not for every interior zoom > 0 available.  
---```
---@param interior integer | string
---@param x number
---@param y number
---@param heading integer
---@param zoom integer
function SetRadarAsInteriorThisFrame(interior, x, y, heading, zoom) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x096EF57A0C999BBA)  
---```
---zoomLevel ranges from 0 to 200  
---```
---@param zoomLevel integer
function SetRadarZoom(zoomLevel) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBD12C5EEE184C337)  
---This native does not have an official description.
---@param zoom number
function SetRadarZoomPrecise(zoom) end

---@deprecated
RespondingAsTemp = SetRadarZoomPrecise

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF98E4B3E56AFC7B1)  
---This native does not have an official description.
---@param blip integer
---@param zoom number
function SetRadarZoomToBlip(blip, zoom) end

---@deprecated
N_0xf98e4b3e56afc7b1 = SetRadarZoomToBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCB7CC0D58405AD41)  
---This native does not have an official description.
---@param zoom number
function SetRadarZoomToDistance(zoom) end

---@deprecated
SetRadarZoomLevelThisFrame = SetRadarZoomToDistance

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x25615540D894B814)  
---Enabling this on a radius blip will make it outline only.\
---Please note that this only works on a **radius** blip (i.e. one generated using [`ADD_BLIP_FOR_RADIUS`](#\_0x46818D79B1F7499A)), not a normal blip.
---@param blip integer
---@param toggle boolean
function SetRadiusBlipEdge(blip, toggle) end

---@deprecated
N_0x25615540d894b814 = SetRadiusBlipEdge

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD68A5FF8A3A89874)  
---```
---Sets the color of HUD_COLOUR_SCRIPT_VARIABLE
---```
---@param r integer
---@param g integer
---@param b integer
---@param a integer
function SetScriptVariableHudColour(r, g, b, a) end

---@deprecated
N_0xd68a5ff8a3a89874 = SetScriptVariableHudColour

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x16A304E6CB2BFAB9)  
---```
---Sets the color of HUD_COLOUR_SCRIPT_VARIABLE_2
---```
---@param r integer
---@param g integer
---@param b integer
---@param a integer
function SetScriptVariable_2HudColour(r, g, b, a) end

---@deprecated
N_0x16a304e6cb2bfab9 = SetScriptVariable_2HudColour

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9E778248D6685FE0)  
---```
---HUD::SET_SOCIAL_CLUB_TOUR("Gallery");
---HUD::SET_SOCIAL_CLUB_TOUR("Missions");
---HUD::SET_SOCIAL_CLUB_TOUR("General");
---HUD::SET_SOCIAL_CLUB_TOUR("Playlists");
---```
---@param name string
function SetSocialClubTour(name) end

---@deprecated
N_0x9e778248d6685fe0 = SetSocialClubTour

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC02F4DBFB51D988B)  
---This native does not have an official description.
---@param align boolean
function SetTextCentre(align) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBE6B23FFA53FB442)  
---```
---colors you input not same as you think?
---A: for some reason its R B G A
---```
---@param red integer
---@param green integer
---@param blue integer
---@param alpha integer
function SetTextColour(red, green, blue, alpha) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1CA3E9EAC9D93E5E)  
---This native does not have an official description.
function SetTextDropShadow() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x465C84BC39F1C351)  
---distance - shadow distance in pixels, both horizontal and vertical
---r, g, b, a - color
---@param distance integer
---@param r integer
---@param g integer
---@param b integer
---@param a integer
function SetTextDropshadow(distance, r, g, b, a) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x441603240D202FA6)  
---**This native does absolutely nothing, just a nullsub**
---@param p0 integer
---@param r integer
---@param g integer
---@param b integer
---@param a integer
function SetTextEdge(p0, r, g, b, a) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x66E0276CC5F6B9DA)  
---```cpp
---enum eTextFonts
---{
---    FONT_STANDARD = 0,
---    FONT_CURSIVE = 1,
---    FONT_ROCKSTAR_TAG = 2,
---    FONT_LEADERBOAR0D = 3,
---    FONT_CONDENSED = 4,
---    FONT_STYLE_FIXED_WIDTH_NUMBERS = 5,
---    FONT_CONDENSED_NOT_GAMERNAME = 6,
---    FONT_STYLE_PRICEDOWN = 7,
---    FONT_STYLE_TAXI = 8,
---}
---```
---@param fontType integer
function SetTextFont(fontType) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x1185A8087587322C)  
---Toggles if the text input box can be opened with [`DISPLAY_ONSCREEN_KEYBOARD`](#\_0x00DC833F2568DBF6).
---@param state boolean
function SetTextInputBoxEnabled(state) end

---@deprecated
N_0x1185a8087587322c = SetTextInputBoxEnabled

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4E096588B13FFECA)  
---```
---Types -  
---0: Center-Justify  
---1: Left-Justify  
---2: Right-Justify  
---Right-Justify requires SET_TEXT_WRAP, otherwise it will draw to the far right of the screen  
---```
---@param justifyType integer
function SetTextJustification(justifyType) end

---@deprecated
N_0x4e096588b13ffeca = SetTextJustification

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA50ABC31E3CDFAFF)  
---This native does not have an official description.
---@param p0 integer
function SetTextLeading(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2513DFB0FB8400FE)  
---This native does not have an official description.
function SetTextOutline() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x038C1F517D7FDCF8)  
---**This native does absolutely nothing, just a nullsub**
---@param p0 boolean
function SetTextProportional(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5F15302936E07111)  
---This native does not have an official description.
---@param renderId integer
function SetTextRenderId(renderId) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6B3C4650BC8BEE47)  
---This native does not have an official description.
---@param toggle boolean
function SetTextRightJustify(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x07C837F9A01C34C9)  
---```
---Size range : 0F to 1.0F
---p0 is unknown and doesn't seem to have an effect, yet in the game scripts it changes to 1.0F sometimes.
---```
---@param scale number
---@param size number
function SetTextScale(scale, size) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x63145D9C883A1A70)  
---```
---It sets the text in a specified box and wraps the text if it exceeds the boundries. Both values are for X axis. Useful when positioning text set to center or aligned to the right.  
---start - left boundry on screen position (0.0 - 1.0)  
---end - right boundry on screen position (0.0 - 1.0)  
---```
---@param start number
---@param end_ number
function SetTextWrap(start, end_) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5E1460624D194A38)  
---Switches the display of the in-game minimap to the Cayo Perico map. This native needs to be called every frame to maintain the toggled state effectively.
---
---```
---NativeDB Introduced: v2189
---```
---@param toggle boolean
function SetUseIslandMap(toggle) end

---@deprecated
SetToggleMinimapHeistIsland = SetUseIslandMap

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6CDD58146A436083)  
---Sets a global mode which makes the pause menu map show 'Destination' instead of 'Waypoint' in the key legend on the
---bottom of the screen.
---
---<!--
---
---Name guess:
---
---  - alphabetical function order, below [SET_USER_RADIO_CONTROL_ENABLED, SET_USE_HI_DOF], above SET_VARIABLE_ON_SOUND.
---
----->
---@param toggle boolean
function SetUseWaypointAsDestination(toggle) end

---@deprecated
N_0x6cdd58146a436083 = SetUseWaypointAsDestination

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7B1776B3B53F8D74)  
---```cpp
---enum eInstructionalButtonTypes
---{
---    NONE = 0,
---    SELECT = 1,
---    OK = 2,
---    YES = 4,
---    BACK = 8,
---    BACK_SELECT = 9,
---    BACK_OK = 10,
---    BACK_YES = 12,
---    CANCEL = 16,
---    CANCEL_SELECT = 17,
---    CANCEL_OK = 18,
---    CANCEL_YES = 20,
---    NO = 32,
---    NO_SELECT = 33,
---    NO_OK = 34,
---    YES_NO = 36,
---    RETRY = 64,
---    RETRY_SELECT = 65,
---    RETRY_OK = 66,
---    RETRY_YES = 68,
---    RETRY_BACK = 72,
---    RETRY_BACK_SELECT = 73,
---    RETRY_BACK_OK = 74,
---    RETRY_BACK_YES = 76,
---    RETRY_CANCEL = 80,
---    RETRY_CANCEL_SELECT = 81,
---    RETRY_CANCEL_OK = 82,
---    RETRY_CANCEL_YES = 84,
---    SKIP = 256,
---    SKIP_SELECT = 257,
---    SKIP_OK = 258,
---    SKIP_YES = 260,
---    SKIP_BACK = 264,
---    SKIP_BACK_SELECT = 265,
---    SKIP_BACK_OK = 266,
---    SKIP_BACK_YES = 268,
---    SKIP_CANCEL = 272,
---    SKIP_CANCEL_SELECT = 273,
---    SKIP_CANCEL_OK = 274,
---    SKIP_CANCEL_YES = 276,
---    CONTINUE = 16384,
---    BACK_CONTINUE = 16392,
---    CANCEL_CONTINUE = 16400,
---    LOADING_SPINNER = 134217728,
---    SELECT_LOADING_SPINNER = 134217729,
---    OK_LOADING_SPINNER = 134217730,
---    YES_LOADING_SPINNER = 134217732,
---    BACK_LOADING_SPINNER = 134217736,
---    BACK_SELECT_LOADING_SPINNER = 134217737,
---    BACK_OK_LOADING_SPINNER = 134217738,
---    BACK_YES_LOADING_SPINNER = 134217740,
---    CANCEL_LOADING_SPINNER = 134217744,
---    CANCEL_SELECT_LOADING_SPINNER = 134217745,
---    CANCEL_OK_LOADING_SPINNER = 134217746,
---    CANCEL_YES_LOADING_SPINNER = 134217748
---}
---```
---
---Note: this list is definitely NOT complete, but these are the ones I've been able to find before giving up because it's such a boring thing to look for 'good' combinations.
---
---**Result of the example code:**
---![](https://i.imgur.com/aG6ROkP.png)
---@param entryLine1 string
---@param instructionalKey integer
---@param entryLine2 string
---@param p3 boolean
---@param p4 integer
---@param background string
---@param p6 string
---@param showBg boolean
---@param errorCode integer
function SetWarningMessage(entryLine1, instructionalKey, entryLine2, p3, p4, background, p6, showBg, errorCode) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0C5A80A9E096D529)  
---This native does not have an official description.
---@param index integer
---@param name string
---@param cash integer
---@param rp integer
---@param lvl integer
---@param colour integer
---@return boolean
function SetWarningMessageOptionItems(index, name, cash, rp, lvl, colour) end

---@deprecated
N_0x0c5a80a9e096d529 = SetWarningMessageOptionItems
---@deprecated
SetWarningMessageListRow = SetWarningMessageOptionItems

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x15803FEC3B9A872B)  
---instructionalKey enum list:
---
---```
---Buttons = {
---      Empty = 0,
---      Select = 1, -- (RETURN)
---      Ok = 2, -- (RETURN)
---      Yes = 4, -- (RETURN)
---      Back = 8, -- (ESC)
---      Cancel = 16, -- (ESC)
---      No = 32, -- (ESC)
---      RetrySpace = 64, -- (SPACE)
---      Restart = 128, -- (SPACE)
---      Skip = 256, -- (SPACE)
---      Quit = 512, -- (ESC)
---      Adjust = 1024, -- (ARROWS)
---      SpaceKey = 2048, -- (SPACE)
---      Share = 4096, -- (SPACE)
---      SignIn = 8192, -- (SPACE)
---      Continue = 16384, -- (RETURN)
---      AdjustLeftRight = 32768, -- (SCROLL L/R)
---      AdjustUpDown = 65536, -- (SCROLL U/D)
---      Overwrite = 131072, -- (SPACE)
---      SocialClubSignup = 262144, -- (RETURN)
---      Confirm = 524288, -- (RETURN)
---      Queue = 1048576, -- (RETURN)
---      RetryReturn = 2097152, -- (RETURN)
---      BackEsc = 4194304, -- (ESC)
---      SocialClub = 8388608, -- (RETURN)
---      Spectate = 16777216, -- (SPACE)
---      OkEsc = 33554432, -- (ESC)
---      CancelTransfer = 67108864, -- (ESC)
---      LoadingSpinner = 134217728,
---      NoReturnToGTA = 268435456, -- (ESC)
---      CancelEsc = 536870912, -- (ESC)
---}
---
---Alt = {
---      Empty = 0,
---      No = 1, -- (SPACE)
---      Host = 2, -- (ESC)
---      SearchForJob = 4, -- (RETURN)
---      ReturnKey = 8, -- (TURN)
---      Freemode = 16, -- (ESC)
---}
---```
---
---**Result of the example code:**
---![](https://i.imgur.com/Cw5GoGs.png)
---@param labelTitle string
---@param labelMsg string
---@param p2 integer
---@param p3 integer
---@param labelMsg2 string
---@param p5 boolean
---@param p6 integer
---@param p7 integer
---@param p8 string
---@param p9 string
---@param background boolean
---@param errorCode integer
function SetWarningMessageWithAlert(labelTitle, labelMsg, p2, p3, labelMsg2, p5, p6, p7, p8, p9, background, errorCode) end

---@deprecated
N_0x15803fec3b9a872b = SetWarningMessageWithAlert
---@deprecated
DrawFrontendAlert = SetWarningMessageWithAlert

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDC38CC1E35B6A5D7)  
---```
---You can only use text entries. No custom text.  
---C# Example :  
---Function.Call(Hash._SET_WARNING_MESSAGE_2, "HUD_QUIT", "HUD_CGIGNORE", 2, "HUD_CGINVITE", 0, -1, 0, 0, 1);  
---you can recreate this easily with scaleforms  
------------------  
---Fixed native name, from before nativedb restoration.  
---```
---
---```
---NativeDB Added Parameter 10: Any p9
---```
---@param titleMsg string
---@param entryLine1 string
---@param flags integer
---@param promptMsg string
---@param p4 boolean
---@param p5 any
---@param background boolean
---@param showBg boolean
---@return integer
function SetWarningMessageWithHeader(titleMsg, entryLine1, flags, promptMsg, p4, p5, background, showBg) end

---@deprecated
SetWarningMessage_2 = SetWarningMessageWithHeader

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x701919482C74B5AB)  
---```
---You can only use text entries. No custom text.  
---```
---
---```
---NativeDB Added Parameter 11: Any p10
---```
---@param entryHeader string
---@param entryLine1 string
---@param instructionalKey any
---@param entryLine2 string
---@param p4 boolean
---@param p5 any
---@param p6 any
---@param p9 boolean
---@return integer, integer
function SetWarningMessageWithHeaderAndSubstringFlags(entryHeader, entryLine1, instructionalKey, entryLine2, p4, p5, p6, p9) end

---@deprecated
SetWarningMessage_3 = SetWarningMessageWithHeaderAndSubstringFlags

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x38B55259C2E078ED)  
---Sets a warning message for one frame with header and upper buttons bit field that don't fit the standard 32 bit set.
---@param headerTextLabel string
---@param line1TextLabel string
---@param buttonsBitField integer
---@param buttonsBitFieldUpper integer
---@param line2TextLabel string
---@param addNumber boolean
---@param numberToAdd integer
---@param firstSubstring string
---@param secondSubstring string
---@param showBackground boolean
---@param errorCode integer
function SetWarningMessageWithHeaderExtended(headerTextLabel, line1TextLabel, buttonsBitField, buttonsBitFieldUpper, line2TextLabel, addNumber, numberToAdd, firstSubstring, secondSubstring, showBackground, errorCode) end

---@deprecated
N_0x38b55259c2e078ed = SetWarningMessageWithHeaderExtended
---@deprecated
SetWarningMessageWithHeaderUnk = SetWarningMessageWithHeaderExtended

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA7E4E2D361C2627F)  
---```
---This native removes the current waypoint from the map.
---Example:
---C#:
---Function.Call(Hash.SET_WAYPOINT_OFF);
---C++:
---HUD::SET_WAYPOINT_OFF();
---```
function SetWaypointOff() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC3B07BA00A83B0F1)  
---This native does not have an official description.
---@param p0 any
function SetWidescreenFormat(p0) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC772A904CDE1186F)  
---Controls the visibility of the "Contact" instructional buttons on the map screen.
---
---```
---NativeDB Introduced: 2545
---```
---@param toggle boolean
function ShowContactInstructionalButton(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDCFB5D4DB8BF367E)  
---Enables or disables the blue half circle around the specified blip on the left side of the blip. This is used to indicate that the player is in your crew in GTA:O. Color is changeable by using [`SET_BLIP_SECONDARY_COLOUR`](#\_0x14892474891E09EB).
---
---Preview:
---
---![](https://i.imgur.com/JgRMbHb.png)
---
---To toggle the right side of the circle use: [`SHOW_FRIEND_INDICATOR_ON_BLIP`](#\_0x23C3EB807312F01A).
---@param blip integer
---@param toggle boolean
function ShowCrewIndicatorOnBlip(blip, toggle) end

---@deprecated
N_0xdcfb5d4db8bf367e = ShowCrewIndicatorOnBlip
---@deprecated
SetBlipCrew = ShowCrewIndicatorOnBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x23C3EB807312F01A)  
---Highlights a blip by a half cyan circle on the right side of the blip, indicating that that player is a friend (in GTA:O). This color can not be changed.
---
---Preview:
---
---![](https://i.imgur.com/v9FsjYl.png)
---
---To toggle the left side (crew member indicator) of the half circle around the blip, use: [`SHOW_CREW_INDICATOR_ON_BLIP`](#\_0xDCFB5D4DB8BF367E).
---@param blip integer
---@param toggle boolean
function ShowFriendIndicatorOnBlip(blip, toggle) end

---@deprecated
N_0x23c3eb807312f01a = ShowFriendIndicatorOnBlip
---@deprecated
SetBlipFriend = ShowFriendIndicatorOnBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCAC2031EBF79B1A8)  
---Adds a orange checkmark on top of a given blip handle.
---
---Preview:
---
---![](https://i.imgur.com/KG9k6Fk.png)
---
---```
---_SHOW_FRIEND_INDICATOR_ON_BLIP* - _SHOW_HEADING_INDICATOR_ON_BLIP*
---```
---
---```
---NativeDB Introduced: v2699
---```
---@param blip integer
---@param toggle boolean
function ShowHasCompletedIndicatorOnBlip(blip, toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x5FBCA48327B914DF)  
---```
---Adds the GTA: Online player heading indicator to a blip.  
---```
---@param blip integer
---@param toggle boolean
function ShowHeadingIndicatorOnBlip(blip, toggle) end

---@deprecated
N_0x5fbca48327b914df = ShowHeadingIndicatorOnBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x75A16C3DA34F1245)  
---This native does not have an official description.
---@param blip integer
---@param toggle boolean
function ShowHeightOnBlip(blip, toggle) end

---@deprecated
N_0x75a16c3da34f1245 = ShowHeightOnBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0B4DF1FA60C0E664)  
---This function shows various HUD (Heads-up Display) components.
---
---Listed below are the integers and the corresponding HUD component.
---
---*   1 : WANTED_STARS
---*   2 : WEAPON_ICON
---*   3 : CASH
---*   4 : MP_CASH
---*   5 : MP_MESSAGE
---*   6 : VEHICLE_NAME
---*   7 : AREA_NAME
---*   8 : VEHICLE_CLASS
---*   9 : STREET_NAME
---*   10 : HELP_TEXT
---*   11 : FLOATING_HELP_TEXT\_1
---*   12 : FLOATING_HELP_TEXT\_2
---*   13 : CASH_CHANGE
---*   14 : RETICLE
---*   15 : SUBTITLE_TEXT
---*   16 : RADIO_STATIONS
---*   17 : SAVING_GAME
---*   18 : GAME_STREAM
---*   19 : WEAPON_WHEEL
---*   20 : WEAPON_WHEEL_STATS
---*   21 : HUD_COMPONENTS
---*   22 : HUD_WEAPONS
---
---These integers also work for the [`HIDE_HUD_COMPONENT_THIS_FRAME`](#\_0x6806C51AD12B83B8) native, but instead hides the HUD component.
---@param id integer
function ShowHudComponentThisFrame(id) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA3C0B359DCB848B6)  
---This native does not have an official description.
---@param blip integer
---@param number integer
function ShowNumberOnBlip(blip, number) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB81656BC81FE24D1)  
---Toggles a cyan outline around the blip.
---
---Color can be changed with [`SET_BLIP_SECONDARY_COLOUR`](#\_0x14892474891E09EB). Enabling this circle will override the "crew" and "friend" half-circles (see [`SHOW_CREW_INDICATOR_ON_BLIP`](#\_0xDCFB5D4DB8BF367E) and [`SHOW_FRIEND_INDICATOR_ON_BLIP`](#\_0x23C3EB807312F01A)).
---@param blip integer
---@param toggle boolean
function ShowOutlineIndicatorOnBlip(blip, toggle) end

---@deprecated
N_0xb81656bc81fe24d1 = ShowOutlineIndicatorOnBlip
---@deprecated
SetBlipFriendly = ShowOutlineIndicatorOnBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF6865E26067B708C)  
---```
---NativeDB Introduced: v3407
---```
---@param toggle boolean
function ShowPurchaseInstructionalButton(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4F38DCA127DAAEA2)  
---SHOW_\*
---
---```
---NativeDB Introduced: v1734
---```
---@param id integer
function ShowScriptedHudComponentThisFrame(id) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x60E892BA4F5BDCA4)  
---This native does not have an official description.
function ShowSigninUi() end

---@deprecated
N_0x60e892ba4f5bdca4 = ShowSigninUi

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF1A6C18B35BCADE6)  
---This native does not have an official description.
---@param p0 boolean
function ShowStartMissionInstructionalButton(p0) end

---@deprecated
N_0xf1a6c18b35bcade6 = ShowStartMissionInstructionalButton

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x74513EA3E505181E)  
---```
---Adds a green checkmark on top of a blip.  
---```
---@param blip integer
---@param toggle boolean
function ShowTickOnBlip(blip, toggle) end

---@deprecated
N_0x74513ea3e505181e = ShowTickOnBlip
---@deprecated
SetBlipChecked = ShowTickOnBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xDB34E8D56FC13B08)  
---Starts a new GPS custom-route, allowing you to plot lines on the map.
---Lines are drawn directly between points.
---The GPS custom route works like the GPS multi route, except it does not follow roads.
---
---**Example result:**
---
---![](https://i.imgur.com/DqmZyp2.png)
---@param hudColor integer
---@param displayOnFoot boolean
---@param followPlayer boolean
function StartGpsCustomRoute(hudColor, displayOnFoot, followPlayer) end

---@deprecated
N_0xdb34e8d56fc13b08 = StartGpsCustomRoute

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3D3D15AF7BCAAF83)  
---Starts a new GPS multi-route, allowing you to create custom GPS paths.
---GPS functions like the waypoint, except it can contain multiple points it's forced to go through.
---Once the player has passed a point, the GPS will no longer force its path through it.
---
---Works independently from the player-placed waypoint and blip routes.
---
---**Example result:**
---
---![](https://i.imgur.com/xIuEhwA.png)
---@param hudColor integer
---@param routeFromPlayer boolean
---@param displayOnFoot boolean
function StartGpsMultiRoute(hudColor, routeFromPlayer, displayOnFoot) end

---@deprecated
N_0x3d3d15af7bcaaf83 = StartGpsMultiRoute

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBA751764F0821256)  
---This native does not have an official description.
function SuppressFrontendRenderingThisFrame() end

---@deprecated
N_0xba751764f0821256 = SuppressFrontendRenderingThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xEC9264727EEC0F28)  
---Disables frontend (works in custom frontends, not sure about regular pause menu) navigation keys on keyboard. Not sure about controller. Does not disable mouse controls. No need to call this every tick.
---
---To enable the keys again, use [`0x14621BB1DF14E2B2`](#\_0x14621BB1DF14E2B2).
function TakeControlOfFrontend() end

---@deprecated
N_0xec9264727eec0f28 = TakeControlOfFrontend

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xADED7F5748ACAFE6)  
---Disables tip notifications enabled by [`THEFEED_AUTO_POST_GAMETIPS_ON`](#\_0x56C8B608CFD49854)
function ThefeedAutoPostGametipsOff() end

---@deprecated
N_0xaded7f5748acafe6 = ThefeedAutoPostGametipsOff
---@deprecated
ThefeedShowGtaoTooltips = ThefeedAutoPostGametipsOff
---@deprecated
ThefeedCommentTeleportPoolOff = ThefeedAutoPostGametipsOff

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x56C8B608CFD49854)  
---Enables loading screen tips to be be shown, blocks other kinds of notifications from being displayed.
---Call [`THEFEED_AUTO_POST_GAMETIPS_OFF`](#\_0xADED7F5748ACAFE6) to disable.
---
---Example result:
---![](https://i.imgur.com/GdRa0kw.png)
function ThefeedAutoPostGametipsOn() end

---@deprecated
N_0x56c8b608cfd49854 = ThefeedAutoPostGametipsOn
---@deprecated
ThefeedCommentTeleportPoolOn = ThefeedAutoPostGametipsOn

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x80FE4F3AB4E1B62A)  
---This native does not have an official description.
function ThefeedClearFrozenPost() end

---@deprecated
N_0x80fe4f3ab4e1b62a = ThefeedClearFrozenPost
---@deprecated
ThefeedFlushPersistent = ThefeedClearFrozenPost

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x32888337579A5970)  
---Stops loading screen tips shown by invoking either `0x488043841BBE156F` or `0x15CFA549788D35EF`
function ThefeedDisableLoadingScreenTips() end

---@deprecated
N_0x32888337579a5970 = ThefeedDisableLoadingScreenTips
---@deprecated
ThefeedDisable = ThefeedDisableLoadingScreenTips

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x15CFA549788D35EF)  
---Displays loading screen tips.
---Seems to do the same as [`_HUD_DISPLAY_LOADING_SCREEN_TIPS`](#\_0x488043841BBE156F).
---Requires [`THEFEED_AUTO_POST_GAMETIPS_ON`](#\_0x56C8B608CFD49854) to be called beforehand.
---Call [`_THEFEED_DISABLE_LOADING_SCREEN_TIPS`](#\_0x32888337579A5970) to disable immediately, or [`THEFEED_AUTO_POST_GAMETIPS_OFF`](#\_0xADED7F5748ACAFE6) to disable after the current tip.
---
---Example result:
---![](https://i.imgur.com/hzaHuPb.png)
function ThefeedDisplayLoadingScreenTips() end

---@deprecated
N_0x15cfa549788d35ef = ThefeedDisplayLoadingScreenTips
---@deprecated
ThefeedEnable = ThefeedDisplayLoadingScreenTips

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA8FDB297A8D25FBA)  
---This native does not have an official description.
function ThefeedFlushQueue() end

---@deprecated
N_0xa8fdb297a8d25fba = ThefeedFlushQueue

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x583049884A2EEE3C)  
---Enables loading screen tips to be be shown (`_0x15CFA549788D35EF` and `_0x488043841BBE156F`), blocks other kinds of notifications from being displayed (at least from current script). Call `0xADED7F5748ACAFE6` to display those again.
function ThefeedForceRenderOff() end

---@deprecated
N_0x583049884a2eee3c = ThefeedForceRenderOff
---@deprecated
ThefeedHideGtaoTooltips = ThefeedForceRenderOff

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA13C11E1B5C06BFC)  
---This native does not have an official description.
function ThefeedForceRenderOn() end

---@deprecated
N_0xa13c11e1b5c06bfc = ThefeedForceRenderOn

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xFDEC055AB549E328)  
---```
---Requires manual management of game stream handles (i.e., 0xBE4390CB40B3E627).
---```
function ThefeedFreezeNextPost() end

---@deprecated
N_0xfdec055ab549e328 = ThefeedFreezeNextPost
---@deprecated
ThefeedSetNextPostPersistent = ThefeedFreezeNextPost

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x82352748437638CA)  
---```
---Returns the handle for the notification currently displayed on the screen. Name may be a hash collision, but describes the function accurately.
---```
---@return integer
function ThefeedGetFirstVisibleDeleteRemaining() end

---@deprecated
N_0x82352748437638ca = ThefeedGetFirstVisibleDeleteRemaining
---@deprecated
GetCurrentNotification = ThefeedGetFirstVisibleDeleteRemaining
---@deprecated
ThefeedGetCurrentNotification = ThefeedGetFirstVisibleDeleteRemaining

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x25F87B30C382FCA7)  
---Once called each frame hides all above radar notifications.
function ThefeedHideThisFrame() end

---@deprecated
N_0x25f87b30c382fca7 = ThefeedHideThisFrame
---@deprecated
HideHudNotificationsThisFrame = ThefeedHideThisFrame

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA9CBFD40B3FA3010)  
---This native does not have an official description.
---@return boolean
function ThefeedIsPaused() end

---@deprecated
N_0xa9cbfd40b3fa3010 = ThefeedIsPaused

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6F1554B0CC2089FA)  
---This native does not have an official description.
---@param toggle boolean
function ThefeedOnlyShowTooltips(toggle) end

---@deprecated
N_0x6f1554b0cc2089fa = ThefeedOnlyShowTooltips

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xFDB423997FA30340)  
---This native does not have an official description.
function ThefeedPause() end

---@deprecated
N_0xfdb423997fa30340 = ThefeedPause

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBE4390CB40B3E627)  
---```
---Removes a notification instantly instead of waiting for it to disappear  
---```
---@param notificationId integer
function ThefeedRemoveItem(notificationId) end

---@deprecated
RemoveNotification = ThefeedRemoveItem

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xFDD85225B2DEA55E)  
---This native does not have an official description.
function ThefeedResetAllParameters() end

---@deprecated
N_0xfdd85225b2dea55e = ThefeedResetAllParameters
---@deprecated
ThefeedClearAnimpostfx = ThefeedResetAllParameters

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE1CD1E48E025E661)  
---This native does not have an official description.
function ThefeedResume() end

---@deprecated
N_0xe1cd1e48e025e661 = ThefeedResume

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x17430B918701C342)  
---This native does not have an official description.
---@param red integer
---@param green integer
---@param blue integer
---@param alpha integer
function ThefeedSetAnimpostfxColor(red, green, blue, alpha) end

---@deprecated
N_0x17430b918701c342 = ThefeedSetAnimpostfxColor
---@deprecated
SetNotificationFlashColor = ThefeedSetAnimpostfxColor

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x17AD8C9706BDD88A)  
---Related to notification color flashing, setting p0 to 0 invalidates a `_SET_NOTIFICATION_FLASH_COLOR` call for the target notification.
---@param count integer
function ThefeedSetAnimpostfxCount(count) end

---@deprecated
N_0x17ad8c9706bdd88a = ThefeedSetAnimpostfxCount

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x4A0C7C9BB10ABB36)  
---```
---Requires GAME_STREAM_ENUMS.MSGTEXT. Default sounds: "DPAD_WEAPON_SCROLL" and "HUD_FRONTEND_DEFAULT_SOUNDSET"
---```
---@param toggle boolean
function ThefeedSetAnimpostfxSound(toggle) end

---@deprecated
N_0x4a0c7c9bb10abb36 = ThefeedSetAnimpostfxSound

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBAE4F9B97CD43B30)  
---```
---If true, remove all feed components instantly. Otherwise tween/animate close each component
---```
---@param toggle boolean
function ThefeedSetFlushAnimpostfx(toggle) end

---@deprecated
N_0xbae4f9b97cd43b30 = ThefeedSetFlushAnimpostfx

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x92F0DA1E27DB96DC)  
---```
---From the decompiled scripts:
---HUD::_92F0DA1E27DB96DC(6);
---HUD::_92F0DA1E27DB96DC(184);
---HUD::_92F0DA1E27DB96DC(190);
---sets background color for the next notification
---6 = red
---184 = green
---190 = yellow
---Here is a list of some colors that can be used: gyazo.com/68bd384455fceb0a85a8729e48216e15
---```
---@param hudColorIndex integer
function ThefeedSetNextPostBackgroundColor(hudColorIndex) end

---@deprecated
N_0x92f0da1e27db96dc = ThefeedSetNextPostBackgroundColor
---@deprecated
SetNotificationBackgroundColor = ThefeedSetNextPostBackgroundColor
---@deprecated
ThefeedNextPostBackgroundColor = ThefeedSetNextPostBackgroundColor

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x55598D21339CB998)  
---This native does not have an official description.
---@param pos number
function ThefeedSetScriptedMenuHeight(pos) end

---@deprecated
N_0x55598d21339cb998 = ThefeedSetScriptedMenuHeight
---@deprecated
ClearNotificationsPos = ThefeedSetScriptedMenuHeight

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB695E2CD0A2DA9EE)  
---This native does not have an official description.
function ThefeedSpsExtendWidescreenOff() end

---@deprecated
N_0xb695e2cd0a2da9ee = ThefeedSpsExtendWidescreenOff
---@deprecated
ThefeedDisableBaselineOffset = ThefeedSpsExtendWidescreenOff

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD4438C0564490E63)  
---This native does not have an official description.
function ThefeedSpsExtendWidescreenOn() end

---@deprecated
N_0xd4438c0564490e63 = ThefeedSpsExtendWidescreenOn
---@deprecated
ThefeedEnableBaselineOffset = ThefeedSpsExtendWidescreenOn

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x317EBA71D7543F52)  
---```
---Used in the native scripts to reference "GET_PEDHEADSHOT_TXD_STRING" and "CHAR_DEFAULT".
---
---NativeDB Introduced: v323
---```
---@param txdString1 string
---@param txnString1 string
---@param txdString2 string
---@param txnString2 string
function ThefeedUpdateItemTexture(txdString1, txnString1, txdString2, txnString2) end

---@deprecated
N_0x317eba71d7543f52 = ThefeedUpdateItemTexture
---@deprecated
ThefeedAddTxdRef = ThefeedUpdateItemTexture

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x6AFDFB93754950C7)  
---This native does not have an official description.
---@param toggle boolean
function ToggleStealthRadar(toggle) end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x72DD432F3CDFC0EE)  
---This native does not have an official description.
---@param posX number
---@param posY number
---@param posZ number
---@param radius number
---@param p4 integer
function TriggerSonarBlip(posX, posY, posZ, radius, p4) end

---@deprecated
N_0x72dd432f3cdfc0ee = TriggerSonarBlip

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x8183455E16C42E3A)  
---This native does not have an official description.
function UnlockMinimapAngle() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3E93E06DB8EF1F30)  
---This native does not have an official description.
function UnlockMinimapPosition() end

---**`HUD` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x170F541E1CADD1DE)  
---```
---Related to displaying cash on the HUD
---Always called before HUD::CHANGE_FAKE_MP_CASH in decompiled scripts
---```
---@param p0 boolean
function UseFakeMpCash(p0) end

---@deprecated
N_0x170f541e1cadd1de = UseFakeMpCash
