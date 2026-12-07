# Changelog

## [1.0.0](https://github.com/HeinoDev/cfx-lua-ls/compare/v1.13.0...v1.0.0) (2026-12-07)


### New Features

* **ai-lib:** ai/cache-* suggests aiLib.cache for PlayerPedId, PlayerId, GetPlayerServerId, the own vehicle and weapon ([f64c02c](https://github.com/HeinoDev/cfx-lua-ls/commit/f64c02c287ac0e4732d12fe8744a8ec8e1be2160))
* **ai-lib:** aiLib. completes the modules of the file's side; ai/wrong-side flags a module of the other side ([3d353b9](https://github.com/HeinoDev/cfx-lua-ls/commit/3d353b9837ba1bbd0a0a4c33135407e4c3f243fa))
* **ai-lib:** events and callbacks of aiLib in the event index ([872dac4](https://github.com/HeinoDev/cfx-lua-ls/commit/872dac40089e886466f3f27b6fe27c1ad9aed60e))
* **ai-lib:** unchecked-net-arg reads aiLib.onClientEvent and aiLib.onClientCallback handlers ([058f755](https://github.com/HeinoDev/cfx-lua-ls/commit/058f755fe037eb7b8c07603355f5bad4b6234115))
* **assets:** decode the coded float channels of ycd clips ([f31a1e0](https://github.com/HeinoDev/cfx-lua-ls/commit/f31a1e00919e3409f2cb6dec37e5acf658009bf9))
* assign-type-mismatch checks table constructor entries against the declared type ([a324c3d](https://github.com/HeinoDev/cfx-lua-ls/commit/a324c3da68ae50fba4e135525628d79624d69c76))
* callback params from overloads, function keyword shows the expected fun, class overload calls, type() keeps fun shapes ([759b062](https://github.com/HeinoDev/cfx-lua-ls/commit/759b06230ccfbb9d922aa2d611cc8009a6eb5b7b))
* cast-local-type and assign-type-mismatch read ---[@type](https://github.com/type) on assignments, literal types, fractional numbers and table&lt;K, V&gt; ([e57b1e5](https://github.com/HeinoDev/cfx-lua-ls/commit/e57b1e50a3958d61e49c9ed9809910d73117b001))
* cfx-lua-ls, a Lua language server for FiveM (CfxLua), ported from LuaLS ([112f7d6](https://github.com/HeinoDev/cfx-lua-ls/commit/112f7d6271135c10aef61dcadc7b24a9477e9e7c))
* closures read upvalues from where they are defined; a local with no value is unknown until written; writes in nested functions do not flow ([dbd6868](https://github.com/HeinoDev/cfx-lua-ls/commit/dbd6868cf473f091208d916ea7df5514bc4f282d))
* diagnostics for enum fields, generic bounds, class overload calls, dot-defined methods, union missing-fields ([73f1e9a](https://github.com/HeinoDev/cfx-lua-ls/commit/73f1e9a24111b4b857b880c80551e3aca784adfa))
* fields written on a class variable are seen through its values; strings read stringlib ([943ed60](https://github.com/HeinoDev/cfx-lua-ls/commit/943ed60d3c3c094c301175980092fa8ce99f8bf8))
* generic arguments of parent classes, methods found through the object's class, class generics in method returns ([519a3d4](https://github.com/HeinoDev/cfx-lua-ls/commit/519a3d4d03da8d24035411e034744f14384aff67))
* generic class operators, params from parent fun fields, LuaLS overload scoring ([f3d1050](https://github.com/HeinoDev/cfx-lua-ls/commit/f3d105069dd0beb61d60150a030d25253924f273))
* generics bound late on returned funs; self of : functions; inherited member functions ([70481a3](https://github.com/HeinoDev/cfx-lua-ls/commit/70481a3af268316b9811b25542bf46b5647a093f))
* GTA V model and animation names on by default, with the asset viewer and stream folder audit ([4efed55](https://github.com/HeinoDev/cfx-lua-ls/commit/4efed55283a59f6700d8c7ab1a99cd592aff911f))
* **ide:** Lua.runtime.special for every builtin the type engine knows, Lua.hover.expandAlias, inference 524 -&gt; 608 of 608 (see docs/ROADMAP.md phase 5) ([4d5e84c](https://github.com/HeinoDev/cfx-lua-ls/commit/4d5e84c9b9d1a94cb15cf860a76dcec72bb0dbd5))
* **ide:** package visibility across files (---[@field](https://github.com/field) package, ---[@package](https://github.com/package), Lua.doc.packageName) reports invisible ([50202b7](https://github.com/HeinoDev/cfx-lua-ls/commit/50202b779da83d44daf419370c022422d583b8ce))
* inference narrows the falsy side, a truthy boolean to true, and type() tests inside and ([4d74bbe](https://github.com/HeinoDev/cfx-lua-ls/commit/4d74bbe66f6647222b60a7bd4136fd63b5732ec7))
* inference reads detached ---[@cast](https://github.com/cast), same-line ---[@type](https://github.com/type) and types and/or as LuaLS does ([dca581c](https://github.com/HeinoDev/cfx-lua-ls/commit/dca581ce6a55427ac2d4d79666354ced44f55d3d))
* inferred types print as LuaLS prints them; type cases run with their LuaLS settings ([6396b37](https://github.com/HeinoDev/cfx-lua-ls/commit/6396b371d67131f9bb5d1329408b23e1b31b1724))
* inline fun&lt;T&gt; generics, callback returns and params bind generics, generic aliases, library generics (next) ([b66a72f](https://github.com/HeinoDev/cfx-lua-ls/commit/b66a72fd2c281359096a9ea8135ed22d02d763c9))
* **lint:** add name-style-check, spell-check, codestyle-check and unnecessary-assert ([b57ad9a](https://github.com/HeinoDev/cfx-lua-ls/commit/b57ad9ad0cbb2ffdc7846af1c0eecfa5e255f483))
* **lint:** ask about a missing addon resource for numbered model names ([daf6882](https://github.com/HeinoDev/cfx-lua-ls/commit/daf68826532264575821ce3a2761bdba2d539b71))
* **lint:** calls to documented functions of other files are checked, overloads included ([c425451](https://github.com/HeinoDev/cfx-lua-ls/commit/c42545100929f5294134810c67f0c312d33b310c))
* **lint:** check calls through exports, lone locals and agreeing definitions ([2a6ce4c](https://github.com/HeinoDev/cfx-lua-ls/commit/2a6ce4c67ce1aa8f15a3efa5e5724b882c90c9e1))
* **lint:** check data_file paths and vehicles.meta models against the resource ([8ee5ed9](https://github.com/HeinoDev/cfx-lua-ls/commit/8ee5ed9b980cbb7068c1c55fb9ae239e9cfc7caf))
* **lint:** check ESX, qb-core and own translation keys ([3404420](https://github.com/HeinoDev/cfx-lua-ls/commit/3404420cd1a573ab8fe860f0e958e0af5f49c4c9))
* **lint:** check item names in inventory calls against the workspace's item lists ([18a971a](https://github.com/HeinoDev/cfx-lua-ls/commit/18a971a9773707a2f45cc79366418785e79d8eea))
* **lint:** FiveM game references: controls, blips, markers, colours, radio stations, zones and key mappings ([a547281](https://github.com/HeinoDev/cfx-lua-ls/commit/a547281df7fefae24be365ffde6c613f32073317))
* **lint:** fivem/event-argument-count and fivem/event-missing-arguments check triggers against their handlers ([8f682bd](https://github.com/HeinoDev/cfx-lua-ls/commit/8f682bddeabf4b52a2214bf256dce742f422d2e2))
* **lint:** fivem/load-order, a global still nil when a file's top-level code runs ([09cc182](https://github.com/HeinoDev/cfx-lua-ls/commit/09cc1825b3697d35d1c1b58d35d66c81af820004))
* **lint:** fivem/unloaded-global, a global defined only in a file no script list of the manifest loads ([ca342ce](https://github.com/HeinoDev/cfx-lua-ls/commit/ca342ce4c5d4a863353a9838edddf2736948c022))
* **lint:** LuaLS diagnostic groups, first finding per place, narrower unnecessary-assert ([949ddd6](https://github.com/HeinoDev/cfx-lua-ls/commit/949ddd6fa393fe5e6a66d8d8237d9d1d4fea05b8))
* **lint:** missing-fields and type mismatches check against classes of the resource's other files ([529a6ff](https://github.com/HeinoDev/cfx-lua-ls/commit/529a6ffc459bc44ec0e1ac3d9540e34359fbbde8))
* **lint:** ox/missing-locale reports locale keys no locale file has ([d057ec6](https://github.com/HeinoDev/cfx-lua-ls/commit/d057ec619da7a6ae6ea034c2e4eab9a7c29a1465))
* **lint:** read models in backticks, spawn helpers, model comparisons and config fields ([017eb02](https://github.com/HeinoDev/cfx-lua-ls/commit/017eb02717c58913af71345578ebf8ca961edae8))
* **lint:** report translation keys one language of the resource lacks ([7a37d2b](https://github.com/HeinoDev/cfx-lua-ls/commit/7a37d2bfb408d3475b3e79f07d290dd04e1ad6eb))
* **lint:** security/sql-concatenation reports values joined into MySQL queries ([7269ef9](https://github.com/HeinoDev/cfx-lua-ls/commit/7269ef961c9b2b5736747be410f130d0dcad027b))
* **lint:** weapon, component, ammo and pickup names: hover, completion and fivem/unknown-weapon ([bcb2eeb](https://github.com/HeinoDev/cfx-lua-ls/commit/bcb2eebcb809279d8ed5551f5f60fabdd70238ca))
* **lsp:** Lua.workspace.library folders give definitions to a single opened resource ([a842781](https://github.com/HeinoDev/cfx-lua-ls/commit/a84278126ed326711da6c8100163ce08572a9bfa))
* Lua 5.5 for GTA V Enhanced behind runtime.version ([1b4a9b8](https://github.com/HeinoDev/cfx-lua-ls/commit/1b4a9b864c4946a47dcbcd29ee6b1d7b795f96fe))
* Lua 5.5 rules for FiveM for GTA V Enhanced: global as a name, assigned for variables, nil errors ([8118124](https://github.com/HeinoDev/cfx-lua-ls/commit/81181247cda5e60d8c56e0409399db4a94b3a35d))
* LuaLS type switches, cfx.lualsCompat, every LuaLS diagnostic case scored with its settings ([a0c8666](https://github.com/HeinoDev/cfx-lua-ls/commit/a0c8666f0c3cbb13526834c2efdbeee335bd8521))
* native facts from docs.fivem.net, weekly native refresh, stricter types ([a399278](https://github.com/HeinoDev/cfx-lua-ls/commit/a39927826e1c7a58b9ec4c7062e119c5d6c2f0b6))
* plugins, each library's knowledge in its own plugin ([#23](https://github.com/HeinoDev/cfx-lua-ls/issues/23)) ([8152e80](https://github.com/HeinoDev/cfx-lua-ls/commit/8152e80fb05b34950ceb83814e38484ed1562c1a))
* **plugins:** JSON plugins name item list files (itemLists: a JSON key path, a returned or assigned Lua table), read from the workspace and, for Lua, as you type ([88942d0](https://github.com/HeinoDev/cfx-lua-ls/commit/88942d0887b9ddc492fb3a285e302218d20437ae))
* **tgiann:** tgiLib item and model calls (tgiann-lib v5 name) next to tgiCore ([1b310cb](https://github.com/HeinoDev/cfx-lua-ls/commit/1b310cb6e1e30a87537b9364e60ed7ee0b88e5c4))
* **ts:** edited TypeScript files update the index without a restart ([4c019d9](https://github.com/HeinoDev/cfx-lua-ls/commit/4c019d91c21e15eed6269578f239d4be3d287cf0))
* **ts:** read exports and events from TypeScript sources ([0a53f11](https://github.com/HeinoDev/cfx-lua-ls/commit/0a53f1152f5e763eac6b1d540b45d3fafbbd2dcd))
* type checks compare table shapes, class-tagged local values and fields typed by the class's own writes ([cff3128](https://github.com/HeinoDev/cfx-lua-ls/commit/cff3128c6ff68e66332d5d6d4df83e58b60a9102))
* type checks read enums and aliases, typed local values, and multi-value calls returned last ([4a55b54](https://github.com/HeinoDev/cfx-lua-ls/commit/4a55b54e0ad63d2d4c7643d0b5e9a22d052e7fcb))
* typed references follow a call's later values and generic returns ([05ba57f](https://github.com/HeinoDev/cfx-lua-ls/commit/05ba57fe77228988c7df8666a2eb7aca1c19f6e7))
* variadic return tails, generic shapes, closure params from bound generics, bare generic classes, integer-keyed constructor reads ([284c943](https://github.com/HeinoDev/cfx-lua-ls/commit/284c943878f11761df77e75b885fb813c5fd659e))
* **vscode:** extension icon, gallery banner and repository links ([2e64e91](https://github.com/HeinoDev/cfx-lua-ls/commit/2e64e91e4342689cc036201b7015015fb9dd2359))
* Zed editor support ([#22](https://github.com/HeinoDev/cfx-lua-ls/issues/22)) ([9d8319f](https://github.com/HeinoDev/cfx-lua-ls/commit/9d8319f3ddaa6d0317394a93be1e43ff6f9a089e))
* **zed:** own CfxLua language (tree-sitter-lua, the Lua extension's queries), so the Lua extension is not needed ([1c92225](https://github.com/HeinoDev/cfx-lua-ls/commit/1c92225586d89dcd32a51ea288d6cef1382b519b))


### Bug Fixes

* **assets:** bound the coded float channels of a clip by its own bits and a per-animation budget ([11b8452](https://github.com/HeinoDev/cfx-lua-ls/commit/11b8452780d26cccaf897ee138ead25823873fae))
* **assets:** bound ycd reading by the page size and reject looping entries ([9dab360](https://github.com/HeinoDev/cfx-lua-ls/commit/9dab360fd0dd447cb1b0430a59c7ca452efffd2c))
* **ide:** a doc tag's description is a comment token, so the editor grammar no longer colours an apostrophe in it as a string ([a4b0d6f](https://github.com/HeinoDev/cfx-lua-ls/commit/a4b0d6f2b164fe1bc9c0ef48b1bd35b83f09e52d))
* **ide:** hover paths are read in a loop, so a.b.b... chains thousands of links long no longer overflow the stack ([6ed7dd5](https://github.com/HeinoDev/cfx-lua-ls/commit/6ed7dd51dffaa442c8027db939aab42cac33bca9))
* **ide:** the table a function M.f() is stored in is a variable token, so the editor grammar no longer colours it as the function name ([de56677](https://github.com/HeinoDev/cfx-lua-ls/commit/de56677f546730df2879c8e523234601320ea503))
* **lint:** cast-local-type checks an a and b value assigned to a local ([59815c8](https://github.com/HeinoDev/cfx-lua-ls/commit/59815c85aba8aba7fe1e472661719289ab15aaa2))
* **lint:** cross-file call checks skip a local shadowing the global and a signature whose types mean other classes here ([6a0d7ac](https://github.com/HeinoDev/cfx-lua-ls/commit/6a0d7acc3cfd49977560e4e778ddd1990b0ffa33))
* **lint:** own deprecations are a struck-through hint, not hidden ([f9b162b](https://github.com/HeinoDev/cfx-lua-ls/commit/f9b162b2b19faff9ab91d294b96275cbfe398e3b))
* **lint:** perf/concat-in-loop skips a local declared in the loop ([923723a](https://github.com/HeinoDev/cfx-lua-ls/commit/923723a0e185fe85b666f8b4c3fa474eb04eeacf))
* **lint:** perf/runtime-load skips file loaders (chunk named [@path](https://github.com/path) or read with LoadResourceFile) ([9d1ce11](https://github.com/HeinoDev/cfx-lua-ls/commit/9d1ce1178eb98a37311b23e54d0a177fe5b54139))
* **lint:** placeholders, own deprecations and directive notes ([588607a](https://github.com/HeinoDev/cfx-lua-ls/commit/588607aef4deaab7fb09a5d5ff1013167475e18c))
* **lint:** re-check open files when a translation table changes ([a7cb45d](https://github.com/HeinoDev/cfx-lua-ls/commit/a7cb45d48966c0f81ed8d9580022ee2c6b50586b))
* **lint:** read reference ids by value, drop build-dependent radio indexes, radio and key mapping near misses as hints ([71dcc31](https://github.com/HeinoDev/cfx-lua-ls/commit/71dcc31aef9201883581d6e5c4b5a387729b2d5b))
* **lint:** unnecessary-assert checks version and side; VS Code declares Lua.spell.dict and Lua.nameStyle.config ([e7376e4](https://github.com/HeinoDev/cfx-lua-ls/commit/e7376e43569a7209e7c5e7fe58442606cb379a30))
* **lint:** unreachable-code stops at a label, which a goto reaches ([4fec77b](https://github.com/HeinoDev/cfx-lua-ls/commit/4fec77b3d8163bd971e07bd2efa3830d0446e8df))
* **lint:** unsigned-hash skips the hash fields game events send unsigned ([288ddb1](https://github.com/HeinoDev/cfx-lua-ls/commit/288ddb1c7867389a2303cb15356d8be3df6e17b4))
* **lsp:** _G.X and _ENV.X define the global X, so ox_lib's lib.onCache and server lib.notify resolve ([55413df](https://github.com/HeinoDev/cfx-lua-ls/commit/55413df45a36d0bc153db7dd7ef128e4ed7f9cbd))
* **lsp:** hover and complete a number from its first digit ([095d02c](https://github.com/HeinoDev/cfx-lua-ls/commit/095d02c27cc651a506d7d48c252861bbe1e1691f))
* **lsp:** hover and completion follow a table an export returns through an alias ([3ec7434](https://github.com/HeinoDev/cfx-lua-ls/commit/3ec7434b54f5b8ed62775f8860d44b5af7758250))
* **lsp:** keep a game reference hover off names that are not plain identifiers ([74edc5f](https://github.com/HeinoDev/cfx-lua-ls/commit/74edc5f60469cdcafac470c0ee84166ed6f2b41f))
* **lsp:** leave true, false and nil to the grammar's constant colour ([d9d51c3](https://github.com/HeinoDev/cfx-lua-ls/commit/d9d51c3d492bb8edf7949fc119216e8f2e601070))
* **lsp:** load-order facts compared by names and order, so an edit that only moves code does not re-lint every open file ([19b26c0](https://github.com/HeinoDev/cfx-lua-ls/commit/19b26c08ad8ac2c93c20d19da7164e04843c8ca7))
* Lua 5.5 globals in the index, symbols and fixes ([988475e](https://github.com/HeinoDev/cfx-lua-ls/commit/988475e8e3aa42f662b2eaff43f40ae8a1abd08b))
* LuaLS's nil rules under strict nil checks; harness guards compat cases and runs compat alone ([a220cef](https://github.com/HeinoDev/cfx-lua-ls/commit/a220ceff0586502c9ae341b4d8b23da0a2af5c04))
* **plugins:** an empty itemLists table turns the item check off; a rescan after a manifest change keeps the JSON plugins ([a1fb31a](https://github.com/HeinoDev/cfx-lua-ls/commit/a1fb31a7becc1af304558c9cdb9d002852aa05cf))
* **plugins:** fivem/missing-translation also reads a t and its wrappers imported from another resource (@tgiann-lib/lib/lang.lua) ([1f860a4](https://github.com/HeinoDev/cfx-lua-ls/commit/1f860a4b25d64b4fa48281df32946b5b806a47e2))
* **plugins:** ox/add-command only in server files that do not use lib.addCommand (it is server only) ([304d499](https://github.com/HeinoDev/cfx-lua-ls/commit/304d499c142474ff81225b6355bfdbead8b3ef5c))
* **release:** bump cfx-lua-assets in Cargo.lock so the release builds with --locked ([6fe1cee](https://github.com/HeinoDev/cfx-lua-ls/commit/6fe1cee6e4e3bc0886445cf374718267c8654a4f))
* typed field rename refuses a global table handed on in the resources searched ([0ddad9f](https://github.com/HeinoDev/cfx-lua-ls/commit/0ddad9f3c17c9cd88a7f0ec76a6d639bbf72910e))
* **types:** a doc comment above a blank line is not the next statement's, as in LuaLS ([7012f31](https://github.com/HeinoDev/cfx-lua-ls/commit/7012f31ed90d9e5911b62b675b0d749ae9665484))
* **types:** a global, local or table with `---[@class](https://github.com/class)` on its assignment has the class's fields in other files ([0f9a2d8](https://github.com/HeinoDev/cfx-lua-ls/commit/0f9a2d8f77021da4d55e4c5dfb7e86053f9197b5))
* **types:** a type() test of a field narrows the field ([a6f7b8d](https://github.com/HeinoDev/cfx-lua-ls/commit/a6f7b8dd869031be1dd413dc33f10f6aa4b5b966))
* **types:** a type() test whose branch rewrites the local narrows it after the if ([515d7dd](https://github.com/HeinoDev/cfx-lua-ls/commit/515d7ddc1aed7fc9f6a58405b8a6358f66b068b8))
* **types:** type(x) tests narrow when false, after an early return and in else branches ([f88de69](https://github.com/HeinoDev/cfx-lua-ls/commit/f88de6972282ddeb07c95e1c5f49bcf145de8a09))
* **types:** x == 'a' or x == 'b' narrows a union of literals to the values tested ([9a2fd65](https://github.com/HeinoDev/cfx-lua-ls/commit/9a2fd650b02a8b1967f626df147ecfab949990ef))
* **workspace:** `check .` inside a resource names it after its folder ([9f9b11c](https://github.com/HeinoDev/cfx-lua-ls/commit/9f9b11c74b630c0c4a6214beef1e9049b4302695))
* **zed:** pass lsp settings and initialization options to the server; README names the Lua extension ([a28e7fe](https://github.com/HeinoDev/cfx-lua-ls/commit/a28e7fe44f5bd46eb1c352c4a4ba911efd07c40a))


### Performance

* cache each local's declaring statement and the typed field writes, linear on long blocks ([fcb1359](https://github.com/HeinoDev/cfx-lua-ls/commit/fcb1359629d5fb59b1042fdf0e220314fd7bb49a))
* **exports:** a resource reading its own exports while registering them builds the list once ([9f9b11c](https://github.com/HeinoDev/cfx-lua-ls/commit/9f9b11c74b630c0c4a6214beef1e9049b4302695))
* index class field writes and class-tagged globals once per file; library calls parse docs only for generics ([a243ac8](https://github.com/HeinoDev/cfx-lua-ls/commit/a243ac8ebf51343e921434200aab11af68e24cb5))
* **plugins:** an imported file named without a glob is looked up directly, not matched against every file of its resource ([3d93eb3](https://github.com/HeinoDev/cfx-lua-ls/commit/3d93eb3eb30267015151adfc581ab74a7cb68a3a))
* **plugins:** item facts kept apart (item_facts hook), so the item index is rebuilt only when an item list changes, not on every locale edit ([ece40b9](https://github.com/HeinoDev/cfx-lua-ls/commit/ece40b9b0eb7c704cf26012350ae11f0dc27cb11))
* **types:** field type narrowing reads only the conditions above the field ([5e4e3d3](https://github.com/HeinoDev/cfx-lua-ls/commit/5e4e3d3870ce7f3e14e9becfffc2a01186ca2e75))


### Miscellaneous Chores

* release 1.0.0 ([6f74cb7](https://github.com/HeinoDev/cfx-lua-ls/commit/6f74cb77fbe89385af80ffdfc6464ac7a234094c))

## [1.13.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.12.0...v1.13.0) (2026-12-06)


### New Features

* **lint:** fivem/unloaded-global, a global defined only in a file no script list of the manifest loads ([ca342ce](https://github.com/TGIANN/cfx-lua-ls/commit/ca342ce4c5d4a863353a9838edddf2736948c022))
* native facts from docs.fivem.net, weekly native refresh, stricter types ([a399278](https://github.com/TGIANN/cfx-lua-ls/commit/a39927826e1c7a58b9ec4c7062e119c5d6c2f0b6))
* **tgiann:** tgiLib item and model calls (tgiann-lib v5 name) next to tgiCore ([1b310cb](https://github.com/TGIANN/cfx-lua-ls/commit/1b310cb6e1e30a87537b9364e60ed7ee0b88e5c4))


### Bug Fixes

* **ide:** a doc tag's description is a comment token, so the editor grammar no longer colours an apostrophe in it as a string ([a4b0d6f](https://github.com/TGIANN/cfx-lua-ls/commit/a4b0d6f2b164fe1bc9c0ef48b1bd35b83f09e52d))
* **ide:** the table a function M.f() is stored in is a variable token, so the editor grammar no longer colours it as the function name ([de56677](https://github.com/TGIANN/cfx-lua-ls/commit/de56677f546730df2879c8e523234601320ea503))
* **lint:** unreachable-code stops at a label, which a goto reaches ([4fec77b](https://github.com/TGIANN/cfx-lua-ls/commit/4fec77b3d8163bd971e07bd2efa3830d0446e8df))
* **plugins:** fivem/missing-translation also reads a t and its wrappers imported from another resource (@tgiann-lib/lib/lang.lua) ([1f860a4](https://github.com/TGIANN/cfx-lua-ls/commit/1f860a4b25d64b4fa48281df32946b5b806a47e2))
* **plugins:** ox/add-command only in server files that do not use lib.addCommand (it is server only) ([304d499](https://github.com/TGIANN/cfx-lua-ls/commit/304d499c142474ff81225b6355bfdbead8b3ef5c))


### Performance

* **plugins:** an imported file named without a glob is looked up directly, not matched against every file of its resource ([3d93eb3](https://github.com/TGIANN/cfx-lua-ls/commit/3d93eb3eb30267015151adfc581ab74a7cb68a3a))

## [1.12.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.11.0...v1.12.0) (2026-12-04)


### New Features

* **plugins:** JSON plugins name item list files (itemLists: a JSON key path, a returned or assigned Lua table), read from the workspace and, for Lua, as you type ([88942d0](https://github.com/TGIANN/cfx-lua-ls/commit/88942d0887b9ddc492fb3a285e302218d20437ae))


### Bug Fixes

* **plugins:** an empty itemLists table turns the item check off; a rescan after a manifest change keeps the JSON plugins ([a1fb31a](https://github.com/TGIANN/cfx-lua-ls/commit/a1fb31a7becc1af304558c9cdb9d002852aa05cf))


### Performance

* **plugins:** item facts kept apart (item_facts hook), so the item index is rebuilt only when an item list changes, not on every locale edit ([ece40b9](https://github.com/TGIANN/cfx-lua-ls/commit/ece40b9b0eb7c704cf26012350ae11f0dc27cb11))

## [1.11.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.10.0...v1.11.0) (2026-12-04)


### New Features

* Zed editor support ([#22](https://github.com/TGIANN/cfx-lua-ls/issues/22)) ([9d8319f](https://github.com/TGIANN/cfx-lua-ls/commit/9d8319f3ddaa6d0317394a93be1e43ff6f9a089e))
* **zed:** own CfxLua language (tree-sitter-lua, the Lua extension's queries), so the Lua extension is not needed ([1c92225](https://github.com/TGIANN/cfx-lua-ls/commit/1c92225586d89dcd32a51ea288d6cef1382b519b))


### Bug Fixes

* **zed:** pass lsp settings and initialization options to the server; README names the Lua extension ([a28e7fe](https://github.com/TGIANN/cfx-lua-ls/commit/a28e7fe44f5bd46eb1c352c4a4ba911efd07c40a))

## [1.10.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.9.0...v1.10.0) (2026-12-04)


### New Features

* plugins, each library's knowledge in its own plugin ([#23](https://github.com/TGIANN/cfx-lua-ls/issues/23)) ([8152e80](https://github.com/TGIANN/cfx-lua-ls/commit/8152e80fb05b34950ceb83814e38484ed1562c1a))

## [1.9.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.8.0...v1.9.0) (2026-12-04)


### New Features

* **lint:** fivem/load-order, a global still nil when a file's top-level code runs ([09cc182](https://github.com/TGIANN/cfx-lua-ls/commit/09cc1825b3697d35d1c1b58d35d66c81af820004))


### Bug Fixes

* **lint:** perf/runtime-load skips file loaders (chunk named [@path](https://github.com/path) or read with LoadResourceFile) ([9d1ce11](https://github.com/TGIANN/cfx-lua-ls/commit/9d1ce1178eb98a37311b23e54d0a177fe5b54139))
* **lsp:** load-order facts compared by names and order, so an edit that only moves code does not re-lint every open file ([19b26c0](https://github.com/TGIANN/cfx-lua-ls/commit/19b26c08ad8ac2c93c20d19da7164e04843c8ca7))

## [1.8.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.7.0...v1.8.0) (2026-12-04)


### New Features

* **lint:** ask about a missing addon resource for numbered model names ([daf6882](https://github.com/TGIANN/cfx-lua-ls/commit/daf68826532264575821ce3a2761bdba2d539b71))
* **lint:** check data_file paths and vehicles.meta models against the resource ([8ee5ed9](https://github.com/TGIANN/cfx-lua-ls/commit/8ee5ed9b980cbb7068c1c55fb9ae239e9cfc7caf))
* **lint:** check item names in inventory calls against the workspace's item lists ([18a971a](https://github.com/TGIANN/cfx-lua-ls/commit/18a971a9773707a2f45cc79366418785e79d8eea))
* **lint:** FiveM game references: controls, blips, markers, colours, radio stations, zones and key mappings ([a547281](https://github.com/TGIANN/cfx-lua-ls/commit/a547281df7fefae24be365ffde6c613f32073317))
* **lint:** read models in backticks, spawn helpers, model comparisons and config fields ([017eb02](https://github.com/TGIANN/cfx-lua-ls/commit/017eb02717c58913af71345578ebf8ca961edae8))
* **lint:** report translation keys one language of the resource lacks ([7a37d2b](https://github.com/TGIANN/cfx-lua-ls/commit/7a37d2bfb408d3475b3e79f07d290dd04e1ad6eb))
* **lint:** weapon, component, ammo and pickup names: hover, completion and fivem/unknown-weapon ([bcb2eeb](https://github.com/TGIANN/cfx-lua-ls/commit/bcb2eebcb809279d8ed5551f5f60fabdd70238ca))


### Bug Fixes

* **lint:** read reference ids by value, drop build-dependent radio indexes, radio and key mapping near misses as hints ([71dcc31](https://github.com/TGIANN/cfx-lua-ls/commit/71dcc31aef9201883581d6e5c4b5a387729b2d5b))
* **lsp:** hover and complete a number from its first digit ([095d02c](https://github.com/TGIANN/cfx-lua-ls/commit/095d02c27cc651a506d7d48c252861bbe1e1691f))
* **lsp:** keep a game reference hover off names that are not plain identifiers ([74edc5f](https://github.com/TGIANN/cfx-lua-ls/commit/74edc5f60469cdcafac470c0ee84166ed6f2b41f))
* **lsp:** leave true, false and nil to the grammar's constant colour ([d9d51c3](https://github.com/TGIANN/cfx-lua-ls/commit/d9d51c3d492bb8edf7949fc119216e8f2e601070))

## [1.7.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.6.1...v1.7.0) (2026-12-03)


### New Features

* **assets:** decode the coded float channels of ycd clips ([f31a1e0](https://github.com/TGIANN/cfx-lua-ls/commit/f31a1e00919e3409f2cb6dec37e5acf658009bf9))
* **lint:** check ESX, qb-core and own translation keys ([3404420](https://github.com/TGIANN/cfx-lua-ls/commit/3404420cd1a573ab8fe860f0e958e0af5f49c4c9))


### Bug Fixes

* **assets:** bound the coded float channels of a clip by its own bits and a per-animation budget ([11b8452](https://github.com/TGIANN/cfx-lua-ls/commit/11b8452780d26cccaf897ee138ead25823873fae))
* **lint:** re-check open files when a translation table changes ([a7cb45d](https://github.com/TGIANN/cfx-lua-ls/commit/a7cb45d48966c0f81ed8d9580022ee2c6b50586b))

## [1.6.1](https://github.com/TGIANN/cfx-lua-ls/compare/v1.6.0...v1.6.1) (2026-12-02)


### Bug Fixes

* **release:** bump cfx-lua-assets in Cargo.lock so the release builds with --locked ([6fe1cee](https://github.com/TGIANN/cfx-lua-ls/commit/6fe1cee6e4e3bc0886445cf374718267c8654a4f))

## [1.6.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.5.0...v1.6.0) (2026-12-02)


### New Features

* GTA V model and animation names on by default, with the asset viewer and stream folder audit ([4efed55](https://github.com/TGIANN/cfx-lua-ls/commit/4efed55283a59f6700d8c7ab1a99cd592aff911f))
* Lua 5.5 for GTA V Enhanced behind runtime.version ([1b4a9b8](https://github.com/TGIANN/cfx-lua-ls/commit/1b4a9b864c4946a47dcbcd29ee6b1d7b795f96fe))
* Lua 5.5 rules for FiveM for GTA V Enhanced: global as a name, assigned for variables, nil errors ([8118124](https://github.com/TGIANN/cfx-lua-ls/commit/81181247cda5e60d8c56e0409399db4a94b3a35d))


### Bug Fixes

* **assets:** bound ycd reading by the page size and reject looping entries ([9dab360](https://github.com/TGIANN/cfx-lua-ls/commit/9dab360fd0dd447cb1b0430a59c7ca452efffd2c))
* Lua 5.5 globals in the index, symbols and fixes ([988475e](https://github.com/TGIANN/cfx-lua-ls/commit/988475e8e3aa42f662b2eaff43f40ae8a1abd08b))

## [1.5.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.4.0...v1.5.0) (2026-11-28)


### New Features

* **ai-lib:** ai/cache-* suggests aiLib.cache for PlayerPedId, PlayerId, GetPlayerServerId, the own vehicle and weapon ([f64c02c](https://github.com/TGIANN/cfx-lua-ls/commit/f64c02c287ac0e4732d12fe8744a8ec8e1be2160))
* **ai-lib:** aiLib. completes the modules of the file's side; ai/wrong-side flags a module of the other side ([3d353b9](https://github.com/TGIANN/cfx-lua-ls/commit/3d353b9837ba1bbd0a0a4c33135407e4c3f243fa))
* **ai-lib:** events and callbacks of aiLib in the event index ([872dac4](https://github.com/TGIANN/cfx-lua-ls/commit/872dac40089e886466f3f27b6fe27c1ad9aed60e))
* **ai-lib:** unchecked-net-arg reads aiLib.onClientEvent and aiLib.onClientCallback handlers ([058f755](https://github.com/TGIANN/cfx-lua-ls/commit/058f755fe037eb7b8c07603355f5bad4b6234115))
* **ts:** edited TypeScript files update the index without a restart ([4c019d9](https://github.com/TGIANN/cfx-lua-ls/commit/4c019d91c21e15eed6269578f239d4be3d287cf0))
* **ts:** read exports and events from TypeScript sources ([0a53f11](https://github.com/TGIANN/cfx-lua-ls/commit/0a53f1152f5e763eac6b1d540b45d3fafbbd2dcd))


### Bug Fixes

* **lint:** own deprecations are a struck-through hint, not hidden ([f9b162b](https://github.com/TGIANN/cfx-lua-ls/commit/f9b162b2b19faff9ab91d294b96275cbfe398e3b))
* **lint:** placeholders, own deprecations and directive notes ([588607a](https://github.com/TGIANN/cfx-lua-ls/commit/588607aef4deaab7fb09a5d5ff1013167475e18c))
* **types:** a global, local or table with `---@class` on its assignment has the class's fields in other files ([0f9a2d8](https://github.com/TGIANN/cfx-lua-ls/commit/0f9a2d8f77021da4d55e4c5dfb7e86053f9197b5))
* **workspace:** `check .` inside a resource names it after its folder ([9f9b11c](https://github.com/TGIANN/cfx-lua-ls/commit/9f9b11c74b630c0c4a6214beef1e9049b4302695))


### Performance

* **exports:** a resource reading its own exports while registering them builds the list once ([9f9b11c](https://github.com/TGIANN/cfx-lua-ls/commit/9f9b11c74b630c0c4a6214beef1e9049b4302695))

## [1.4.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.3.0...v1.4.0) (2026-11-26)


### New Features

* **lint:** calls to documented functions of other files are checked, overloads included ([c425451](https://github.com/TGIANN/cfx-lua-ls/commit/c42545100929f5294134810c67f0c312d33b310c))
* **lint:** check calls through exports, lone locals and agreeing definitions ([2a6ce4c](https://github.com/TGIANN/cfx-lua-ls/commit/2a6ce4c67ce1aa8f15a3efa5e5724b882c90c9e1))
* **lint:** fivem/event-argument-count and fivem/event-missing-arguments check triggers against their handlers ([8f682bd](https://github.com/TGIANN/cfx-lua-ls/commit/8f682bddeabf4b52a2214bf256dce742f422d2e2))
* **lint:** missing-fields and type mismatches check against classes of the resource's other files ([529a6ff](https://github.com/TGIANN/cfx-lua-ls/commit/529a6ffc459bc44ec0e1ac3d9540e34359fbbde8))
* **lint:** ox/missing-locale reports locale keys no locale file has ([d057ec6](https://github.com/TGIANN/cfx-lua-ls/commit/d057ec619da7a6ae6ea034c2e4eab9a7c29a1465))
* **lint:** security/sql-concatenation reports values joined into MySQL queries ([7269ef9](https://github.com/TGIANN/cfx-lua-ls/commit/7269ef961c9b2b5736747be410f130d0dcad027b))


### Bug Fixes

* **lint:** cast-local-type checks an a and b value assigned to a local ([59815c8](https://github.com/TGIANN/cfx-lua-ls/commit/59815c85aba8aba7fe1e472661719289ab15aaa2))
* **lint:** cross-file call checks skip a local shadowing the global and a signature whose types mean other classes here ([6a0d7ac](https://github.com/TGIANN/cfx-lua-ls/commit/6a0d7acc3cfd49977560e4e778ddd1990b0ffa33))
* **lint:** perf/concat-in-loop skips a local declared in the loop ([923723a](https://github.com/TGIANN/cfx-lua-ls/commit/923723a0e185fe85b666f8b4c3fa474eb04eeacf))
* **lint:** unsigned-hash skips the hash fields game events send unsigned ([288ddb1](https://github.com/TGIANN/cfx-lua-ls/commit/288ddb1c7867389a2303cb15356d8be3df6e17b4))
* **lsp:** hover and completion follow a table an export returns through an alias ([3ec7434](https://github.com/TGIANN/cfx-lua-ls/commit/3ec7434b54f5b8ed62775f8860d44b5af7758250))
* **types:** a doc comment above a blank line is not the next statement's, as in LuaLS ([7012f31](https://github.com/TGIANN/cfx-lua-ls/commit/7012f31ed90d9e5911b62b675b0d749ae9665484))
* **types:** a type() test of a field narrows the field ([a6f7b8d](https://github.com/TGIANN/cfx-lua-ls/commit/a6f7b8dd869031be1dd413dc33f10f6aa4b5b966))
* **types:** a type() test whose branch rewrites the local narrows it after the if ([515d7dd](https://github.com/TGIANN/cfx-lua-ls/commit/515d7ddc1aed7fc9f6a58405b8a6358f66b068b8))
* **types:** type(x) tests narrow when false, after an early return and in else branches ([f88de69](https://github.com/TGIANN/cfx-lua-ls/commit/f88de6972282ddeb07c95e1c5f49bcf145de8a09))
* **types:** x == 'a' or x == 'b' narrows a union of literals to the values tested ([9a2fd65](https://github.com/TGIANN/cfx-lua-ls/commit/9a2fd650b02a8b1967f626df147ecfab949990ef))


### Performance

* **types:** field type narrowing reads only the conditions above the field ([5e4e3d3](https://github.com/TGIANN/cfx-lua-ls/commit/5e4e3d3870ce7f3e14e9becfffc2a01186ca2e75))

## [1.3.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.2.0...v1.3.0) (2026-11-26)


### New Features

* **lsp:** Lua.workspace.library folders give definitions to a single opened resource ([a842781](https://github.com/TGIANN/cfx-lua-ls/commit/a84278126ed326711da6c8100163ce08572a9bfa))


### Bug Fixes

* **lsp:** _G.X and _ENV.X define the global X, so ox_lib's lib.onCache and server lib.notify resolve ([55413df](https://github.com/TGIANN/cfx-lua-ls/commit/55413df45a36d0bc153db7dd7ef128e4ed7f9cbd))

## [1.2.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.1.0...v1.2.0) (2026-11-26)


### New Features

* **vscode:** extension icon, gallery banner and repository links ([2e64e91](https://github.com/TGIANN/cfx-lua-ls/commit/2e64e91e4342689cc036201b7015015fb9dd2359))

## [1.1.0](https://github.com/TGIANN/cfx-lua-ls/compare/v1.0.0...v1.1.0) (2026-11-26)


### New Features

* callback params from overloads, function keyword shows the expected fun, class overload calls, type() keeps fun shapes ([8b3266f](https://github.com/TGIANN/cfx-lua-ls/commit/8b3266f2b54c69d382e531408b477006d2e2c70c))
* closures read upvalues from where they are defined; a local with no value is unknown until written; writes in nested functions do not flow ([7515538](https://github.com/TGIANN/cfx-lua-ls/commit/75155382eb8998dec378d525334ce95d5e69d6ac))
* diagnostics for enum fields, generic bounds, class overload calls, dot-defined methods, union missing-fields ([8a4c342](https://github.com/TGIANN/cfx-lua-ls/commit/8a4c342fbf8608aa1df3f1edd089d07473499b40))
* fields written on a class variable are seen through its values; strings read stringlib ([1af746f](https://github.com/TGIANN/cfx-lua-ls/commit/1af746fc15f48a620fef5264476f3a808b21a624))
* generic arguments of parent classes, methods found through the object's class, class generics in method returns ([7517971](https://github.com/TGIANN/cfx-lua-ls/commit/7517971e89b1c260c01a767de77ddb254d7f1689))
* generic class operators, params from parent fun fields, LuaLS overload scoring ([56ecf8e](https://github.com/TGIANN/cfx-lua-ls/commit/56ecf8e80baa3f464e696febe9b0aa14afe607f7))
* generics bound late on returned funs; self of : functions; inherited member functions ([2d2c763](https://github.com/TGIANN/cfx-lua-ls/commit/2d2c763b7d16ee2b824857bbe1c965baedf26ace))
* **ide:** Lua.runtime.special for every builtin the type engine knows, Lua.hover.expandAlias, inference 524 -&gt; 608 of 608 (see docs/ROADMAP.md phase 5) ([8d3ee8b](https://github.com/TGIANN/cfx-lua-ls/commit/8d3ee8b2ae31e446393ff41e1033e72549443a44))
* **ide:** package visibility across files (---[@field](https://github.com/field) package, ---[@package](https://github.com/package), Lua.doc.packageName) reports invisible ([d7d8bab](https://github.com/TGIANN/cfx-lua-ls/commit/d7d8bab6585018763cd69bafd8c006c53b09afa0))
* inferred types print as LuaLS prints them; type cases run with their LuaLS settings ([ecf1cc8](https://github.com/TGIANN/cfx-lua-ls/commit/ecf1cc882bfa27d5cd7eadf8b903bc5aadc1a4fe))
* inline fun&lt;T&gt; generics, callback returns and params bind generics, generic aliases, library generics (next) ([9274ab8](https://github.com/TGIANN/cfx-lua-ls/commit/9274ab83b63a952734218cba4bfc187e8d25c5a4))
* **lint:** add name-style-check, spell-check, codestyle-check and unnecessary-assert ([cd6f1d3](https://github.com/TGIANN/cfx-lua-ls/commit/cd6f1d316e623b958930222eedc08ee76f3ff638))
* **lint:** LuaLS diagnostic groups, first finding per place, narrower unnecessary-assert ([c3c7a25](https://github.com/TGIANN/cfx-lua-ls/commit/c3c7a258ddac7e153b8d2fdbad724df87c094c71))
* LuaLS type switches, cfx.lualsCompat, every LuaLS diagnostic case scored with its settings ([bb027ec](https://github.com/TGIANN/cfx-lua-ls/commit/bb027ecc1908dd3dbdb2e7ab59ff7fec1d2a3898))
* type checks compare table shapes, class-tagged local values and fields typed by the class's own writes ([384181c](https://github.com/TGIANN/cfx-lua-ls/commit/384181c29f7253ad20a8752ab0de4a2fd848c0cd))
* variadic return tails, generic shapes, closure params from bound generics, bare generic classes, integer-keyed constructor reads ([9fd9456](https://github.com/TGIANN/cfx-lua-ls/commit/9fd9456ea9f345217e7b2eb83cd5d869c7b4ce26))


### Bug Fixes

* **ide:** hover paths are read in a loop, so a.b.b... chains thousands of links long no longer overflow the stack ([5b3face](https://github.com/TGIANN/cfx-lua-ls/commit/5b3face02bc431446564f54359d5029415414bf7))
* **lint:** unnecessary-assert checks version and side; VS Code declares Lua.spell.dict and Lua.nameStyle.config ([a9aebaf](https://github.com/TGIANN/cfx-lua-ls/commit/a9aebaf5acae330bda57b9451133cc683e0e7cc9))
* LuaLS's nil rules under strict nil checks; harness guards compat cases and runs compat alone ([901ad2a](https://github.com/TGIANN/cfx-lua-ls/commit/901ad2a5b76dca0d325867bebcb22df9fffc1d16))


### Performance

* index class field writes and class-tagged globals once per file; library calls parse docs only for generics ([15b1be9](https://github.com/TGIANN/cfx-lua-ls/commit/15b1be9247e331a46efc9ea693a4e516e39beca5))


### Documentation

* **roadmap:** record the corpus A baseline measurement ([8965621](https://github.com/TGIANN/cfx-lua-ls/commit/8965621ac98f5282ea7bcbf593bfc643f55484f8))

## 1.0.0 (2026-11-18)


### New Features

* assign-type-mismatch checks table constructor entries against the declared type ([6341350](https://github.com/TGIANN/cfx-lua-ls/commit/6341350ea3a9464f24229e3bd3ff695cc546d02b))
* cast-local-type and assign-type-mismatch read ---[@type](https://github.com/type) on assignments, literal types, fractional numbers and table&lt;K, V&gt; ([85ecfaf](https://github.com/TGIANN/cfx-lua-ls/commit/85ecfaf081a857dbb38a3dac456d98016b6d21bc))
* cfx-lua-ls, a Lua language server for FiveM (CfxLua), ported from LuaLS ([8e94d8e](https://github.com/TGIANN/cfx-lua-ls/commit/8e94d8ebd8bea3bed0d087cfc92859a53f7a5f2b))
* inference narrows the falsy side, a truthy boolean to true, and type() tests inside and ([6fb7eb0](https://github.com/TGIANN/cfx-lua-ls/commit/6fb7eb098ced89f67c491e09bdc290761e46b014))
* inference reads detached ---[@cast](https://github.com/cast), same-line ---[@type](https://github.com/type) and types and/or as LuaLS does ([21d7eda](https://github.com/TGIANN/cfx-lua-ls/commit/21d7edac67bd7938d548d0f3e4e123ef68cbb3fe))
* type checks read enums and aliases, typed local values, and multi-value calls returned last ([9787701](https://github.com/TGIANN/cfx-lua-ls/commit/978770179491d04ab1141b4e63a7b2a7949b330a))
* typed references follow a call's later values and generic returns ([027aba4](https://github.com/TGIANN/cfx-lua-ls/commit/027aba4eaeea87a109909c0af04847e84f478c0e))


### Bug Fixes

* typed field rename refuses a global table handed on in the resources searched ([6a059ba](https://github.com/TGIANN/cfx-lua-ls/commit/6a059ba3ae27e478f61c14ee7f71b3be5e4dfd4f))


### Performance

* cache each local's declaring statement and the typed field writes, linear on long blocks ([06c563d](https://github.com/TGIANN/cfx-lua-ls/commit/06c563dcaf0000d4d879f6acd8add541b00f13ee))


### Miscellaneous Chores

* release 1.0.0 ([ef91832](https://github.com/TGIANN/cfx-lua-ls/commit/ef91832519cddc43dd3170e190b8f8c17ce8264b))
