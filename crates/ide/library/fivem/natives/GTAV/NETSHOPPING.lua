---@meta

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0395CB47B022E62C)  
---This native does not have an official description.
---@param p0? integer
---@return boolean, integer
function N_0x0395cb47b022e62c(p0) end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x170910093218C8B9)  
---This native does not have an official description.
---@param p0? integer
---@return boolean, integer
function N_0x170910093218c8b9(p0) end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x357B152EF96C30B6)  
---This native does not have an official description.
---@return any
function N_0x357b152ef96c30b6() end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x613F125BA3BD2EB9)  
---This native does not have an official description.
---@return boolean
function N_0x613f125ba3bd2eb9() end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x72EB7BA9B69BF6AB)  
---This native does not have an official description.
---@return boolean
function N_0x72eb7ba9b69bf6ab() end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x74A0FD0688F1EE45)  
---```
---NET_GAMESERVER_*
---```
---@param p0 integer
---@return integer
function N_0x74a0fd0688f1ee45(p0) end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x79EDAC677CA62F81)  
---```
---NET_GAMESERVER_*
---
---Checks if the transaction status is equal to 3.
---
---NativeDB Introduced: v1365
---```
---@param transactionId integer
---@return boolean
function N_0x79edac677ca62f81(transactionId) end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x85F6C9ABA1DE2BCF)  
---This native does not have an official description.
---@return any
function N_0x85f6c9aba1de2bcf() end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC13C38E47EA5DF31)  
---This native does not have an official description.
---@param p0? integer
---@return boolean, integer
function N_0xc13c38e47ea5df31(p0) end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC830417D630A50F9)  
---```
---NET_GAMESERVER_*
---
---Checks if the transaction status is equal to 1.
---
---NativeDB Introduced: v1365
---```
---@param transactionId integer
---@return boolean
function N_0xc830417d630a50f9(transactionId) end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE3E5A7C64CA2C6ED)  
---This native does not have an official description.
---@return any
function N_0xe3e5a7c64ca2c6ed() end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xF30980718C8ED876)  
---This native does not have an official description.
---@param quantity integer
---@return boolean, integer
function NetGameserverBasketAddItem(quantity) end

---@deprecated
N_0xf30980718c8ed876 = NetGameserverBasketAddItem
---@deprecated
NetworkShopBasketAddItem = NetGameserverBasketAddItem

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE1A0450ED46A7812)  
---This native does not have an official description.
---@param p0 any
---@param p1? integer
---@return boolean, integer
function NetGameserverBasketApplyServerData(p0, p1) end

---@deprecated
N_0xe1a0450ed46a7812 = NetGameserverBasketApplyServerData
---@deprecated
NetworkShopBasketApplyServerData = NetGameserverBasketApplyServerData

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xFA336E7F40C0A0D0)  
---```
---NativeDB Introduced: v372
---```
---@return boolean
function NetGameserverBasketDelete() end

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA65568121DF2EA26)  
---This native does not have an official description.
---@return boolean
function NetGameserverBasketEnd() end

---@deprecated
N_0xa65568121df2ea26 = NetGameserverBasketEnd
---@deprecated
N_0xe547e9114277098f = NetGameserverBasketEnd
---@deprecated
NetworkShopBasketEnd = NetGameserverBasketEnd

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x27F76CC6C55AD30E)  
---This native does not have an official description.
---@return boolean
function NetGameserverBasketIsFull() end

---@deprecated
N_0x27f76cc6c55ad30e = NetGameserverBasketIsFull
---@deprecated
NetworkShopBasketIsFull = NetGameserverBasketIsFull

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x279F08B1A4B29B7E)  
---This native does not have an official description.
---@param categoryHash integer | string
---@param actionHash integer | string
---@param flags integer
---@return boolean, integer
function NetGameserverBasketStart(categoryHash, actionHash, flags) end

---@deprecated
NetworkShopBasketStart = NetGameserverBasketStart

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3C5FD37B5499582E)  
---This native does not have an official description.
---@param categoryHash integer | string
---@param itemHash integer | string
---@param actionTypeHash integer | string
---@param value integer
---@param flags integer
---@return boolean, integer
function NetGameserverBeginService(categoryHash, itemHash, actionTypeHash, value, flags) end

---@deprecated
N_0x3c5fd37b5499582e = NetGameserverBeginService
---@deprecated
NetworkShopBeginService = NetGameserverBeginService

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x3C4487461E9B0DCB)  
---This native does not have an official description.
---@return boolean
function NetGameserverCatalogIsReady() end

---@deprecated
N_0x3c4487461e9b0dcb = NetGameserverCatalogIsReady

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xBD4D7EAF8A30F637)  
---This native does not have an official description.
---@param name string
---@return boolean
function NetGameserverCatalogItemExists(name) end

---@deprecated
N_0xbd4d7eaf8a30f637 = NetGameserverCatalogItemExists
---@deprecated
NetworkShopIsItemUnlocked = NetGameserverCatalogItemExists
---@deprecated
NetworkShopDoesItemExist = NetGameserverCatalogItemExists

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x247F0F73A182EA0B)  
---This native does not have an official description.
---@param hash integer | string
---@return boolean
function NetGameserverCatalogItemExistsHash(hash) end

---@deprecated
N_0x247f0f73a182ea0b = NetGameserverCatalogItemExistsHash
---@deprecated
NetworkShopIsItemUnlockedHash = NetGameserverCatalogItemExistsHash
---@deprecated
NetworkShopDoesItemExistHash = NetGameserverCatalogItemExistsHash

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x39BE7CEA8D9CC8E6)  
---This native does not have an official description.
---@param transactionId integer
---@return boolean
function NetGameserverCheckoutStart(transactionId) end

---@deprecated
N_0x39be7cea8d9cc8e6 = NetGameserverCheckoutStart
---@deprecated
NetworkShopCheckoutStart = NetGameserverCheckoutStart

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x51F1A8E48C3D2F6D)  
---This native does not have an official description.
---@param slot integer
---@param transfer boolean
---@param reason integer | string
---@return boolean
function NetGameserverDeleteCharacterSlot(slot, transfer, reason) end

---@deprecated
N_0x51f1a8e48c3d2f6d = NetGameserverDeleteCharacterSlot

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x0A6D923DFFC9BD89)  
---This native does not have an official description.
---@return integer
function NetGameserverDeleteCharacterSlotGetStatus() end

---@deprecated
N_0x0a6d923dffc9bd89 = NetGameserverDeleteCharacterSlotGetStatus

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x112CEF1615A1139F)  
---This native does not have an official description.
---@return boolean
function NetGameserverDeleteSetTelemetryNonceSeed() end

---@deprecated
N_0x112cef1615a1139f = NetGameserverDeleteSetTelemetryNonceSeed
---@deprecated
NetworkShopDeleteSetTelemetryNonceSeed = NetGameserverDeleteSetTelemetryNonceSeed

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xE2A99A9B524BEFFF)  
---This native does not have an official description.
---@param transactionId integer
---@return boolean
function NetGameserverEndService(transactionId) end

---@deprecated
N_0xe2a99a9b524befff = NetGameserverEndService
---@deprecated
NetworkShopEndService = NetGameserverEndService
---@deprecated
NetworkShopTerminateService = NetGameserverEndService

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x35A1B3E1D1315CFA)  
---```
---Note: only one of the arguments can be set to true at a time
---```
---@param inventory boolean
---@param playerbalance boolean
---@return boolean
function NetGameserverGetBalance(inventory, playerbalance) end

---@deprecated
N_0x35a1b3e1d1315cfa = NetGameserverGetBalance

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xCF38DAFBB49EDE5E)  
---This native does not have an official description.
---@param state? integer
---@return boolean, integer
function NetGameserverGetCatalogState(state) end

---@deprecated
N_0xcf38dafbb49ede5e = NetGameserverGetCatalogState

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC27009422FCCA88D)  
---```
---bool is always true in game scripts  
---```
---@param itemHash integer | string
---@param categoryHash integer | string
---@param p2 boolean
---@return integer
function NetGameserverGetPrice(itemHash, categoryHash, p2) end

---@deprecated
NetworkShopGetPrice = NetGameserverGetPrice

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x897433D292B44130)  
---This native does not have an official description.
---@return boolean, integer, boolean
function NetGameserverGetTransactionManagerData() end

---@deprecated
N_0x897433d292b44130 = NetGameserverGetTransactionManagerData

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2B949A1E6AEC8F6A)  
---This native does not have an official description.
---@return boolean
function NetGameserverIsCatalogValid() end

---@deprecated
N_0x2b949a1e6aec8f6a = NetGameserverIsCatalogValid

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x810E8431C0614BF9)  
---This native does not have an official description.
---@return boolean
function NetGameserverIsSessionRefreshPending() end

---@deprecated
N_0x810e8431c0614bf9 = NetGameserverIsSessionRefreshPending
---@deprecated
NetworkShopGetTransactionsDisabled = NetGameserverIsSessionRefreshPending

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xB24F0944DA203D9E)  
---This native does not have an official description.
---@param charSlot integer
---@return boolean
function NetGameserverIsSessionValid(charSlot) end

---@deprecated
N_0xb24f0944da203d9e = NetGameserverIsSessionValid
---@deprecated
NetworkShopGetTransactionsEnabledForCharacter = NetGameserverIsSessionValid

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x2F41D51BA3BCD1F1)  
---This native does not have an official description.
---@param charSlot integer
---@return boolean
function NetGameserverSessionApplyReceivedData(charSlot) end

---@deprecated
N_0x2f41d51ba3bcd1f1 = NetGameserverSessionApplyReceivedData
---@deprecated
NetworkShopSessionApplyReceivedData = NetGameserverSessionApplyReceivedData

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x9507D4271988E1AE)  
---This native does not have an official description.
---@param p0 integer
---@return boolean
function NetGameserverSetTelemetryNonceSeed(p0) end

---@deprecated
N_0x9507d4271988e1ae = NetGameserverSetTelemetryNonceSeed
---@deprecated
NetworkShopSetTelemetryNonceSeed = NetGameserverSetTelemetryNonceSeed

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xA135AC892A58FC07)  
---This native does not have an official description.
---@param charSlot integer
---@return boolean
function NetGameserverStartSession(charSlot) end

---@deprecated
N_0xa135ac892a58fc07 = NetGameserverStartSession
---@deprecated
NetworkShopStartSession = NetGameserverStartSession

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xD47A2C1BA117471D)  
---This native does not have an official description.
---@param charSlot integer
---@param amount integer
---@return boolean
function NetGameserverTransferBankToWallet(charSlot, amount) end

---@deprecated
N_0xd47a2c1ba117471d = NetGameserverTransferBankToWallet
---@deprecated
NetworkTransferBankToWallet = NetGameserverTransferBankToWallet

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x23789E777D14CE44)  
---```
---Same as 0x350AA5EBC03D3BD2
---```
---@return integer
function NetGameserverTransferCashGetStatus() end

---@deprecated
N_0x23789e777d14ce44 = NetGameserverTransferCashGetStatus

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x350AA5EBC03D3BD2)  
---```
---Same as 0x23789E777D14CE44
---```
---@return integer
function NetGameserverTransferCashGetStatus_2() end

---@deprecated
N_0x350aa5ebc03d3bd2 = NetGameserverTransferCashGetStatus_2

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x498C1E05CE5F7877)  
---```
---Used to be NETWORK_SHOP_CASH_TRANSFER_SET_TELEMETRY_NONCE_SEED
---```
---@return boolean
function NetGameserverTransferCashSetTelemetryNonceSeed() end

---@deprecated
N_0x498c1e05ce5f7877 = NetGameserverTransferCashSetTelemetryNonceSeed
---@deprecated
NetworkShopCashTransferSetTelemetryNonceSeed = NetGameserverTransferCashSetTelemetryNonceSeed

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0xC2F7FE5309181C7D)  
---This native does not have an official description.
---@param charSlot integer
---@param amount integer
---@return boolean
function NetGameserverTransferWalletToBank(charSlot, amount) end

---@deprecated
N_0xc2f7fe5309181c7d = NetGameserverTransferWalletToBank
---@deprecated
NetworkTransferWalletToBank = NetGameserverTransferWalletToBank

---**`NETSHOPPING` `client`**  
---[Native Documentation](https://docs.fivem.net/natives/?_0x7D2708796355B20B)  
---```
---NativeDB Introduced: v1290
---```
---@return boolean
function NetGameserverUseServerTransactions() end
