# Changelog

## [0.13.0](https://github.com/vvvlladimir/Encrust/compare/v0.12.0...v0.13.0) (2027-01-02)


### ✨ New

* **app:** remember the window size ([#408](https://github.com/vvvlladimir/Encrust/issues/408)) ([1807668](https://github.com/vvvlladimir/Encrust/commit/180766841b00aa30336f05833e9434d2374b3164))
* **i18n:** add Brazilian Portuguese translation ([#375](https://github.com/vvvlladimir/Encrust/issues/375)) ([b477f09](https://github.com/vvvlladimir/Encrust/commit/b477f096c417d71295a850560e63afd1a6fb1150))
* **i18n:** add Simplified Chinese translation ([#395](https://github.com/vvvlladimir/Encrust/issues/395)) ([0ec6063](https://github.com/vvvlladimir/Encrust/commit/0ec60635ac98345872962fad3fe35afeb560f342))
* **ui:** draw the window with its own icon set ([#386](https://github.com/vvvlladimir/Encrust/issues/386)) ([75ee2f1](https://github.com/vvvlladimir/Encrust/commit/75ee2f1ad24ec8fcaf52c28c150535e2998a03b9))


### 🐛 Fixed

* **app:** keep the shrinkage calculator within its card ([#392](https://github.com/vvvlladimir/Encrust/issues/392)) ([a52e96e](https://github.com/vvvlladimir/Encrust/commit/a52e96e71ee3786b273f11653ffae74b82fe5400))
* **app:** scale the smallest window size only once ([1807668](https://github.com/vvvlladimir/Encrust/commit/180766841b00aa30336f05833e9434d2374b3164))
* **cli:** count supports as opening stands them ([#385](https://github.com/vvvlladimir/Encrust/issues/385)) ([7b05665](https://github.com/vvvlladimir/Encrust/commit/7b0566534502ea773d9b30ede76c441b288d1c1d))
* **cli:** refuse points for supports on a project given no profile ([#397](https://github.com/vvvlladimir/Encrust/issues/397)) ([dfa1511](https://github.com/vvvlladimir/Encrust/commit/dfa151195167c47d645c4695d0c00c461fa1e7b1))
* **cli:** refuse the flags that shape models on several projects ([#389](https://github.com/vvvlladimir/Encrust/issues/389)) ([4ad8252](https://github.com/vvvlladimir/Encrust/commit/4ad8252109027e0fcd91087ab20d375b09dfd840)), refs [#377](https://github.com/vvvlladimir/Encrust/issues/377)
* **cli:** say which plates a project laid beside others leaves out ([#391](https://github.com/vvvlladimir/Encrust/issues/391)) ([53b60b9](https://github.com/vvvlladimir/Encrust/commit/53b60b9e078f455b4688471c5a9ae7986c3e7732))
* **preview:** draw the layer and its area with tolerance compensation ([225d95b](https://github.com/vvvlladimir/Encrust/commit/225d95b29a253c7b4674525cafc40a1eccf5c4be)), refs [#398](https://github.com/vvvlladimir/Encrust/issues/398)
* **settings:** keep the walls of the tolerance drawing from crossing ([2081f95](https://github.com/vvvlladimir/Encrust/commit/2081f95a9228cf4c043182102440961ea46eba45)), refs [#393](https://github.com/vvvlladimir/Encrust/issues/393)
* **slicer:** join a broken outline before closing it ([#410](https://github.com/vvvlladimir/Encrust/issues/410)) ([f60d9d1](https://github.com/vvvlladimir/Encrust/commit/f60d9d13489b9ab1684e27ccdd38e13ffc290c88))
* **web:** keep following a print when its picture cannot be read ([86c390a](https://github.com/vvvlladimir/Encrust/commit/86c390a8f2d580dbfed00c0388ca5423bf593d9e))

## [0.12.0](https://github.com/vvvlladimir/Encrust/compare/v0.11.0...v0.12.0) (2026-12-27)


### ✨ New

* **app:** go back to the home view with Alt H ([#361](https://github.com/vvvlladimir/Encrust/issues/361)) ([3cae4f0](https://github.com/vvvlladimir/Encrust/commit/3cae4f06da6657edd11b0730525542df29dbaffb))
* **app:** offer the Czech koruna among a resin's currencies ([#343](https://github.com/vvvlladimir/Encrust/issues/343)) ([31ed065](https://github.com/vvvlladimir/Encrust/commit/31ed065667826ca0fcb576fbbf8a887d81382bea))
* **app:** show the menus in the macOS menu bar ([#352](https://github.com/vvvlladimir/Encrust/issues/352)) ([418f15e](https://github.com/vvvlladimir/Encrust/commit/418f15e46cba3a5ec1b5b0ec25d70b048aac1eae))
* **mobile:** Enhance app and web features for mobile and tablet usability ([#335](https://github.com/vvvlladimir/Encrust/issues/335)) ([47b062e](https://github.com/vvvlladimir/Encrust/commit/47b062e85194ca59650fcbbeedf2f1d7c7034636))
* **plate:** try other orders and turns before leaving a model out ([ffde421](https://github.com/vvvlladimir/Encrust/commit/ffde421276c10e6bcd2001c50ebda326e115f099))
* **supports:** keep automatic tips off a face's edges by an offset ([47edd8b](https://github.com/vvvlladimir/Encrust/commit/47edd8b0e1509648513deca443ac000bbecde2bb))
* **supports:** set a sphere tip's neck, and read a tip's strength at it ([c38c60b](https://github.com/vvvlladimir/Encrust/commit/c38c60b86900d38b760dc87b4e8bd5f257f7709b)), refs [#357](https://github.com/vvvlladimir/Encrust/issues/357)
* **updates:** update an installed copy the way it was installed ([#378](https://github.com/vvvlladimir/Encrust/issues/378)) ([3dd9786](https://github.com/vvvlladimir/Encrust/commit/3dd9786654799075a5df0dbbdece18ef176d1d53))
* **window:** let it snow on the start page around the New Year ([04df730](https://github.com/vvvlladimir/Encrust/commit/04df730ab6080ea4f86eedeb915cced8f03f2742))


### 🐛 Fixed

* **analysis:** name a model left in mid-air as an island ([#356](https://github.com/vvvlladimir/Encrust/issues/356)) ([8c0102d](https://github.com/vvvlladimir/Encrust/commit/8c0102daabc5eb038e24277035c31bce6dccf1cb))
* **anycubic:** leave the per-layer flag clear for a ramp in .pwsz files ([#339](https://github.com/vvvlladimir/Encrust/issues/339)) ([0a74c96](https://github.com/vvvlladimir/Encrust/commit/0a74c96a755a08878c46b6771a8eba5ae78b26ee))
* **app:** ask about unsaved work when macOS quits Encrust ([#355](https://github.com/vvvlladimir/Encrust/issues/355)) ([093bda4](https://github.com/vvvlladimir/Encrust/commit/093bda476437d1b760ed4681873f72f78d244449))
* **app:** keep Encrust running when a file dialog is resized on macOS ([#341](https://github.com/vvvlladimir/Encrust/issues/341)) ([8c8acea](https://github.com/vvvlladimir/Encrust/commit/8c8acea8b1f018c3442dbfabb33ad29c6a0a5a41))
* **app:** let an expanded save dialog be resized on macOS ([#345](https://github.com/vvvlladimir/Encrust/issues/345)) ([e03b837](https://github.com/vvvlladimir/Encrust/commit/e03b8377db52cfc0fe622a0abdb21a0f26d6b618))
* **app:** let Esc close an open menu before it deselects ([#363](https://github.com/vvvlladimir/Encrust/issues/363)) ([d853990](https://github.com/vvvlladimir/Encrust/commit/d853990bf1c542e778033b566b5e32cf57c6217b))
* **app:** resize the window by its edges and show its icon in the Linux dock ([#382](https://github.com/vvvlladimir/Encrust/issues/382)) ([fa97c22](https://github.com/vvvlladimir/Encrust/commit/fa97c221f05eebbdb2a2186d3660546ddf76a307))
* **app:** say that Repair removes the supports ([#362](https://github.com/vvvlladimir/Encrust/issues/362)) ([0c70ec8](https://github.com/vvvlladimir/Encrust/commit/0c70ec85006e765041031d4056da812649305df7))
* **app:** show kg whole in the list of a resin's price units ([#336](https://github.com/vvvlladimir/Encrust/issues/336)) ([d50c72f](https://github.com/vvvlladimir/Encrust/commit/d50c72f43e86a0a10bd573ddc94021037817dbc3))
* **cli:** keep --printer and --resin on projects laid together ([#370](https://github.com/vvvlladimir/Encrust/issues/370)) ([bb41f63](https://github.com/vvvlladimir/Encrust/commit/bb41f6398549289a8aea913d74865dccd8e143b4))
* **cli:** replace a file only when a run should, and only once it has ended well ([#366](https://github.com/vvvlladimir/Encrust/issues/366)) ([a4792c8](https://github.com/vvvlladimir/Encrust/commit/a4792c8c6a08c813fa5caa86b7aa4f1f46598518))
* **cli:** stop promptly on Ctrl-C and SIGTERM, and clean up ([#358](https://github.com/vvvlladimir/Encrust/issues/358)) ([8a5f57b](https://github.com/vvvlladimir/Encrust/commit/8a5f57bf52dd6fa8771b25901d6dbefb0e69072f))
* **document:** count frozen support trees when models are laid out ([#369](https://github.com/vvvlladimir/Encrust/issues/369)) ([f462ccd](https://github.com/vvvlladimir/Encrust/commit/f462ccdb8c07787bafcf492c44b1eccfcc993f8c))
* **document:** stand supports anew in place of frozen trees ([#367](https://github.com/vvvlladimir/Encrust/issues/367)) ([e8047f6](https://github.com/vvvlladimir/Encrust/commit/e8047f66bd5469e301e508c40a53499e998b0e05))
* **geometry:** drop the vertices of dropped faces, so the model's height follows ([#373](https://github.com/vvvlladimir/Encrust/issues/373)) ([852fa45](https://github.com/vvvlladimir/Encrust/commit/852fa45bec1736523100409b250cdc45c104f3c9))
* **import:** stitch seams as a model opens, in every door alike ([#350](https://github.com/vvvlladimir/Encrust/issues/350)) ([d867acf](https://github.com/vvvlladimir/Encrust/commit/d867acfb55ba395beb3a814c62e05a3dc48300aa))
* keep what a run was asked for, in projects, recipes and MCP jobs ([#340](https://github.com/vvvlladimir/Encrust/issues/340)) ([e3ea2cb](https://github.com/vvvlladimir/Encrust/commit/e3ea2cb3e92abbeb93f0dd76afbe80ab4eab8799))
* **mcp:** start a project naming no printer on the standard machine ([#371](https://github.com/vvvlladimir/Encrust/issues/371)) ([3c40103](https://github.com/vvvlladimir/Encrust/commit/3c4010314289fb08dd40d05a7ddc46e50f34b805))
* **profiles:** keep the printers when a cached build outlives its ([9b39eb7](https://github.com/vvvlladimir/Encrust/commit/9b39eb72bf17761b5b8c0238118d7e54c32a74be))
* **recipe:** leave the raft alone when Check's answers add supports ([#372](https://github.com/vvvlladimir/Encrust/issues/372)) ([430269c](https://github.com/vvvlladimir/Encrust/commit/430269ca6dd34a655bf58ca351951b8c11a65d21))
* **supports:** keep a model on its raft, and its height, the same after every edit ([#379](https://github.com/vvvlladimir/Encrust/issues/379)) ([5a22dec](https://github.com/vvvlladimir/Encrust/commit/5a22dec5837619b0193a7d1f5d63c498b882ff1c))
* **supports:** keep a profile's clearance round the tip too, and count ([d38db78](https://github.com/vvvlladimir/Encrust/commit/d38db78854076d9dca3d39193a805e46e2b8f5b0))
* **supports:** keep the supports a repaired surface still holds ([#368](https://github.com/vvvlladimir/Encrust/issues/368)) ([e59d2f5](https://github.com/vvvlladimir/Encrust/commit/e59d2f5132e6d6478018ba77f3bd70a67d8ebcd1)), refs [#351](https://github.com/vvvlladimir/Encrust/issues/351)
* **volume:** drill a scaled model as deep as its wall as printed ([#354](https://github.com/vvvlladimir/Encrust/issues/354)) ([6b52474](https://github.com/vvvlladimir/Encrust/commit/6b524748f3304dc996a08e735d2b28e9abd3d3ae))
* **volume:** keep the supports beside a polygon drain hole ([#353](https://github.com/vvvlladimir/Encrust/issues/353)) ([da459a2](https://github.com/vvvlladimir/Encrust/commit/da459a2a9b2e98e543d10c17f2332ea219ac88ac))
* **web:** ship the browser module in parts under the host's file limit ([d2cdb6c](https://github.com/vvvlladimir/Encrust/commit/d2cdb6c31aa587ebf36ec2b01126a70d226ee341))

## [0.11.0](https://github.com/vvvlladimir/Encrust/compare/v0.10.0...v0.11.0) (2026-12-18)


### ✨ New

* **AA:** Add Z-AA raster layer handling ([#312](https://github.com/vvvlladimir/Encrust/issues/312)) ([d8eb2b7](https://github.com/vvvlladimir/Encrust/commit/d8eb2b7cd5bb7d5aa39a595cb99d2480dbea394a))
* **cut:** Implement angled plane cuts and improve point selection accuracy ([#311](https://github.com/vvvlladimir/Encrust/issues/311)) ([1d7a1be](https://github.com/vvvlladimir/Encrust/commit/1d7a1be8c8fe49403e9d0aedea4771f34305695f))
* **drain:** Enhance drilling and project management features ([#325](https://github.com/vvvlladimir/Encrust/issues/325)) ([a3cb3e8](https://github.com/vvvlladimir/Encrust/commit/a3cb3e8533b18d5b31985bf2581955050ef480a8))
* **export:** write the plate's models as a 3MF or an STL ([b9f3445](https://github.com/vvvlladimir/Encrust/commit/b9f3445a412bb734eb898272e5268fcdec032b4a))
* **gizmo:** slide models across the plate at their height with the ([09441cd](https://github.com/vvvlladimir/Encrust/commit/09441cda3f1f17b5fd00df60b4209a1e49cf83f8))
* **plates:** each plate on its own printer and resin, all plates side by side, Send all to each plate's printer ([#323](https://github.com/vvvlladimir/Encrust/issues/323)) ([c15549d](https://github.com/vvvlladimir/Encrust/commit/c15549d8e2ef87a692407da137cf42bb5abc5799))
* **project:** name the oldest format that reads a project ([1303e59](https://github.com/vvvlladimir/Encrust/commit/1303e5955640f1e7c81a84e06a1aa3fd7a656346))
* **settings:** show each motion move as stretches near the film and ([8334eb8](https://github.com/vvvlladimir/Encrust/commit/8334eb81155c39169bdb66bd44db990c84122645)), refs [#308](https://github.com/vvvlladimir/Encrust/issues/308)
* **supports:** carry one end of a support and leave the other where it ([b4db9d8](https://github.com/vvvlladimir/Encrust/commit/b4db9d822c13c3eced469d255716deb6634e6a33))
* **supports:** carry picked supports along an axis or plane with ([148d6b9](https://github.com/vvvlladimir/Encrust/commit/148d6b9b348b2009705a1dcffff1caabe3b44913))
* **viewport:** draw supports whole, as tips or as contacts; tips from ([6fc9d0a](https://github.com/vvvlladimir/Encrust/commit/6fc9d0a0feb020275caeaef4ee061491a8214ef4))


### 🐛 Fixed

* **ci:** box the server's edit future, unlink private constants in ([9590870](https://github.com/vvvlladimir/Encrust/commit/9590870d4768d232e43f505e71fce286036aa2ac))
* **engine:** leave what stands past the plate out of the file's picture ([c54adda](https://github.com/vvvlladimir/Encrust/commit/c54adda7d7715d8a0fb1e693a6e595b9eebb6562)), refs [#296](https://github.com/vvvlladimir/Encrust/issues/296)
* **hollow:** Fix cavity handling in hollow models with relief or labels ([#300](https://github.com/vvvlladimir/Encrust/issues/300)) ([c71c9e9](https://github.com/vvvlladimir/Encrust/commit/c71c9e9d071a54f36bdec58fb153e28d16f6c4ca))
* **position:** turn, reset, lift and stand every picked model, not only ([d811b44](https://github.com/vvvlladimir/Encrust/commit/d811b44fb56d187da1e06026097aacfe3e192fb2))
* **profiles:** refuse an import Encrust cannot read with what the ([41e716d](https://github.com/vvvlladimir/Encrust/commit/41e716d4f07a57cb010cba9d9f5b27130802a486))
* **project:** show a card while the project saves, Saved once on disk. ([b7cb911](https://github.com/vvvlladimir/Encrust/commit/b7cb911ab24a2151b489219194b897dcf47dac90))
* **resin:** keep a rest typed on a printer that only rests. Closes [#318](https://github.com/vvvlladimir/Encrust/issues/318) ([28256c9](https://github.com/vvvlladimir/Encrust/commit/28256c93e48630d5c70742c00ddbb819d98dcf21))
* **send:** start a file only where it landed, send a sliced file to the ([d37a3e5](https://github.com/vvvlladimir/Encrust/commit/d37a3e59408a6bf86cd1e9258fe176350e651c7a))
* **support:** Fix leaning support level handling ([#304](https://github.com/vvvlladimir/Encrust/issues/304)) ([c788680](https://github.com/vvvlladimir/Encrust/commit/c788680fbb14efe339da794e4c6d5df13affe4ce))
* **supports:** act on the picked models only ([#287](https://github.com/vvvlladimir/Encrust/issues/287)) ([c4637c1](https://github.com/vvvlladimir/Encrust/commit/c4637c109e7f93864383736553a5f22c096123a0))


### ⚡ Faster

* **drain:** cut a hole through the faces near it alone ([418add3](https://github.com/vvvlladimir/Encrust/commit/418add33a1ea3d196aa74d4841e7ece0484e70a4))
* **meeting, viewport:** keep many overlapping models responsive ([#324](https://github.com/vvvlladimir/Encrust/issues/324)) ([1b3a78a](https://github.com/vvvlladimir/Encrust/commit/1b3a78af052ab5372d28a8aeb02e918245df653f))

## [0.10.0](https://github.com/vvvlladimir/Encrust/compare/v0.9.0...v0.10.0) (2026-12-10)


### ✨ New

* **cut:** Add curved cutting and segmentation features  ([#275](https://github.com/vvvlladimir/Encrust/issues/275)) ([0bc4c90](https://github.com/vvvlladimir/Encrust/commit/0bc4c90216f4bfa5ba40f2fa9bdf7782d2fd1590))
* **encrust-app:** hide the picked models with H, show every one with ([10a9b5f](https://github.com/vvvlladimir/Encrust/commit/10a9b5f2bbd81639b9d5aefbce353310f9415583))
* **encrust-app:** name a piece's role after a dot in its kind's grey ([a8acff9](https://github.com/vvvlladimir/Encrust/commit/a8acff9d0a5ed72211320208241a15e694cf06f7))
* **encrust-app:** show a job's progress only in the notice stack ([e135152](https://github.com/vvvlladimir/Encrust/commit/e13515212990fdd08971a7719f5025cd69155047))
* **MCP:** Enhance AI integration with MCP server, rendering, and job preparation ([#269](https://github.com/vvvlladimir/Encrust/issues/269)) ([3eb9694](https://github.com/vvvlladimir/Encrust/commit/3eb969454260c292b64821a199ec2c1b366e8c2e))
* **support:** Enhance support structures and fix stability issues ([#273](https://github.com/vvvlladimir/Encrust/issues/273)) ([bf6d693](https://github.com/vvvlladimir/Encrust/commit/bf6d6936f5cddaffb706a7333dc4e326fc58cd61))


### 🐛 Fixed

* **dlp-plate:** Fix DLP projector plate layout and improve bottom layer support ([#282](https://github.com/vvvlladimir/Encrust/issues/282)) ([0a7ee26](https://github.com/vvvlladimir/Encrust/commit/0a7ee261632c5365fe010e36ff59718e2cedf940))
* **encrust-app:** nest corners of cards round the controls they hold ([9439ac4](https://github.com/vvvlladimir/Encrust/commit/9439ac4d553617319101b241e17903b73e7df9ca))
* **support:** Fix profile linking in core engine ([#274](https://github.com/vvvlladimir/Encrust/issues/274)) ([46eee52](https://github.com/vvvlladimir/Encrust/commit/46eee529edcc48e27c214b2548bbfc8a58ce987c))


### ⚡ Faster

* **core-engine:** drill a model once for every pose its orient proves ([ab8cd27](https://github.com/vvvlladimir/Encrust/commit/ab8cd2785a2dbe880b06de1bc5a1fb9401c5f7fc))

## [0.9.0](https://github.com/vvvlladimir/Encrust/compare/v0.8.0...v0.9.0) (2026-11-17)


### ✨ New

* **app:** give macOS an Encrust menu and an About that names the ([58ca7f7](https://github.com/vvvlladimir/Encrust/commit/58ca7f75ff7d61e3882e0dca27f154d1d4092dd4))
* **app:** keep a copy of an unsaved plate and offer it after a crash ([a17cf36](https://github.com/vvvlladimir/Encrust/commit/a17cf36e4b1c7792d0e3f2bb48e461705497b4a6))
* **app:** offer the panic the window closed on at the next start & ([cc01f4a](https://github.com/vvvlladimir/Encrust/commit/cc01f4a52200308efc6073ce4ee394d89bae1919))
* **app:** open an .encrust project from the file manager ([447571f](https://github.com/vvvlladimir/Encrust/commit/447571ff676597e49e53a552de8828ae2651af8a))
* **app:** size the interface from Settings and ctrl/cmd +/-/0 ([10ff30c](https://github.com/vvvlladimir/Encrust/commit/10ff30c8d9fd52a05f285b20379f17f4a7888fab))
* **hollow:** one cavity through parts, wall at its thinnest ([da676e4](https://github.com/vvvlladimir/Encrust/commit/da676e4bb06a7997dbfd28b85fd59fe644408f38))
* **supports:** space Medium and Heavy by what a tip holds ([ff8b3b6](https://github.com/vvvlladimir/Encrust/commit/ff8b3b66f4cf7fccb7c330555b0021ad0f8c9966))


### 🐛 Fixed

* **app:** a plate left on Auto follows Auto saved or reset in Settings ([7d842bf](https://github.com/vvvlladimir/Encrust/commit/7d842bf059ad5b49c41586de33ccc160c482d113))
* **hollow:** keep only cavity pieces inside the model and clean of stray ([f5688ca](https://github.com/vvvlladimir/Encrust/commit/f5688ca16c128cc07b817dc0c3200dea0622aaec))

## [0.8.0](https://github.com/vvvlladimir/Encrust/compare/v0.7.0...v0.8.0) (2026-11-12)


### ✨ New

* **app:** let an import be cancelled and show its progress ([01ddf29](https://github.com/vvvlladimir/Encrust/commit/01ddf298c4df4cc634f1b7709fbace2ffff0a38f))
* **app:** Measure takes a point on a support as well as on a model ([20e4159](https://github.com/vvvlladimir/Encrust/commit/20e4159f57a29c952c193ad6518014f605884706))
* **app:** send a file sliced earlier to the plate's printer from the ([c3cba7a](https://github.com/vvvlladimir/Encrust/commit/c3cba7aa88e7788b6e8253e0c97584d063738b3f))
* **app:** zoom towards the point under the cursor ([01fca9e](https://github.com/vvvlladimir/Encrust/commit/01fca9e802dbbbcf543a0fab574c3d8b44a3ed32))
* **check:** Enhance and optimise check features ([#259](https://github.com/vvvlladimir/Encrust/issues/259)) ([07b1e46](https://github.com/vvvlladimir/Encrust/commit/07b1e4625d1067e0b2b4f0d74ea7b114c21e5fc0))
* **inspector:** step Move and Rotate along the model's own axes in ([96c72ce](https://github.com/vvvlladimir/Encrust/commit/96c72ce6c9ec820cc53d9637a03458906bb019f2))
* **measure:** measure along a model's surface ([c748577](https://github.com/vvvlladimir/Encrust/commit/c748577e97911f7848fd558d16b7cc1b17e3e88c))
* **recipe:** Refactor and enhance recipe handling, CLI, and add auto-pipeline feature ([#258](https://github.com/vvvlladimir/Encrust/issues/258)) ([8730279](https://github.com/vvvlladimir/Encrust/commit/873027944594354186899cc2152621633e2f7220))
* **support:** Enhance support structures and automatic tip sizing features ([#260](https://github.com/vvvlladimir/Encrust/issues/260)) ([d4b387e](https://github.com/vvvlladimir/Encrust/commit/d4b387ec9702712ffa782f27688c17cdc0cd6441))
* **thumbnails:** Enhance preview handling and rendering for thumbnails ([#257](https://github.com/vvvlladimir/Encrust/issues/257)) ([5743d0e](https://github.com/vvvlladimir/Encrust/commit/5743d0ea0e4b8343428599c1d464fad16c99a58c))
* **web:** add loading progress and instant updates for browser build ([6671d8c](https://github.com/vvvlladimir/Encrust/commit/6671d8cc78e69ff83259ae487b01fd4c3579d456))


### 🐛 Fixed

* **anycubic:** state the SUBIMGS table's whole length at revision 518 ([95d4553](https://github.com/vvvlladimir/Encrust/commit/95d45534799183ad97124f9454c40556248c2473))
* **app:** an opened project stands the plate under the printer it names ([984bede](https://github.com/vvvlladimir/Encrust/commit/984bede05d1817c08f78e8a298618d83f8cebe5f))
* **app:** no line under the plate card's primary; notices fit a split ([c1bf8f7](https://github.com/vvvlladimir/Encrust/commit/c1bf8f7ed4a890e8e7b00ce6443600f5c864d90b))
* **app:** only scan network when a printer is selected ([67deb3a](https://github.com/vvvlladimir/Encrust/commit/67deb3a611031b40a81ab3074889d571e4712f4d))
* **app:** the hint bar stays centred under the tool row with the ([404f9d0](https://github.com/vvvlladimir/Encrust/commit/404f9d01d9a300e9931bc0abe6280e50696e02a9))
* **creality:** write each .cxdlpv4 machine the layer codec it reads ([46889e3](https://github.com/vvvlladimir/Encrust/commit/46889e3ca7d38e6123a61af657ea5f9dd2d233ea))
* **drain:** a hole cuts the raft and never a support tree ([9ff36ee](https://github.com/vvvlladimir/Encrust/commit/9ff36eed5b508568cd951c517232b084da9fd5a0))
* **drain:** a hole takes away the supports whose tips it drills out ([5a4e64f](https://github.com/vvvlladimir/Encrust/commit/5a4e64fc097102dfe836f6f46bc2cef175cbc4bf))
* **drain:** stop a hole set by hand at its depth on a hollow model ([7bc5cc0](https://github.com/vvvlladimir/Encrust/commit/7bc5cc0c8ab92d31427669c8f2a508998484bd6b))
* **picker:** name the file a machine is sliced into ([8b087ca](https://github.com/vvvlladimir/Encrust/commit/8b087ca81dd3347365b30f1f8ff1343cfafecbee))
* **summary:** time the plate from its floor, lift included ([c802de8](https://github.com/vvvlladimir/Encrust/commit/c802de81e515ffc97fa32a19702e56dd6b879501))
* **supports:** carry the drawn columns and patches with a model moved ([c037073](https://github.com/vvvlladimir/Encrust/commit/c037073d83003a0475844a0f04d7d0f10be7e31d))

## [0.7.0](https://github.com/vvvlladimir/Encrust/compare/v0.6.0...v0.7.0) (2026-11-04)


### ✨ New

* **hollow:** add model-fitting and rod placement for keep-solid ([a1d0a17](https://github.com/vvvlladimir/Encrust/commit/a1d0a17c2472c54f9b8e988e05be29b06d53993d))
* **intersection:** Add plate standing check and warning for models on plate ([#250](https://github.com/vvvlladimir/Encrust/issues/250)) ([28454b0](https://github.com/vvvlladimir/Encrust/commit/28454b076d848ac6ba69132fc49bcd874bc1b118))
* **mesh-io:** read 3MF with quick-xml and zip 9, drop threemf2 ([cf129a2](https://github.com/vvvlladimir/Encrust/commit/cf129a23bea65d7db0e26e918df32076a2bb2904))
* **render:** Add render UI layout, widgets, and viewport interactions ([#248](https://github.com/vvvlladimir/Encrust/issues/248)) ([de34a2d](https://github.com/vvvlladimir/Encrust/commit/de34a2dab657d3d73a7eafd41450564455f87b3f))
* **samples:** fetch large remote test prints on demand ([71631ea](https://github.com/vvvlladimir/Encrust/commit/71631eac0073923c9698dcaa5a3bb6ad49d24492))


### 🐛 Fixed

* **app:** list each extension once in the save dialog ([4149102](https://github.com/vvvlladimir/Encrust/commit/41491020fd83ebeef5fb7a1685d31e9d6af40ac1)), closes [#251](https://github.com/vvvlladimir/Encrust/issues/251)
* **mesh-io:** refuse OBJ relative face indices before the first element ([5e316a3](https://github.com/vvvlladimir/Encrust/commit/5e316a30909a6b372de25b6af14f6117dec87669))

## [0.6.0](https://github.com/vvvlladimir/Encrust/compare/v0.5.0...v0.6.0) (2026-10-29)


### ✨ New

* **app:** rail over the inspector, one press on the plate card ([4ef1fac](https://github.com/vvvlladimir/Encrust/commit/4ef1fac954efad8a91071d8f03e83bd944c015ea))
* **cli:** pick a project's plates, control a printer, refuse silent ([74bc532](https://github.com/vvvlladimir/Encrust/commit/74bc5323123edbedceb1fd15a2ff26d1c179adb7))
* **core-volume:** support drilling holes into model supports ([880687f](https://github.com/vvvlladimir/Encrust/commit/880687fc0a730fd517f46b69893f1eefcc04d9be))
* **printers:** Add new printer formats, profiles and enhance format support ([#145](https://github.com/vvvlladimir/Encrust/issues/145)) ([e3cbd66](https://github.com/vvvlladimir/Encrust/commit/e3cbd6618defb01dc401b9af53789153d698f6d3))
* **repair:** enhance repair functionality ([#144](https://github.com/vvvlladimir/Encrust/issues/144)) ([589d77f](https://github.com/vvvlladimir/Encrust/commit/589d77f3e510d40c45cdd5f8821345bf7307246e))
* **settings:** add support and auto profile editing forms ([88eef7a](https://github.com/vvvlladimir/Encrust/commit/88eef7aefee2c194345ea1e749e4646e430589d3))
* **supports:** Enhance CLI and supports with new features and refactorings ([#143](https://github.com/vvvlladimir/Encrust/issues/143)) ([9b08070](https://github.com/vvvlladimir/Encrust/commit/9b0807052c8bd3b19de9533227da996ce9eaeb21))
* **volume:** support walled holes drilled before hollowing ([9055452](https://github.com/vvvlladimir/Encrust/commit/9055452c5849ebfca980585296261a480cae3beb))


### 🐛 Fixed

* **drain:** Implement exact intersection of model solids with hole bodies ([#142](https://github.com/vvvlladimir/Encrust/issues/142)) ([95742dd](https://github.com/vvvlladimir/Encrust/commit/95742ddebedcc44139cb2f49c239c6ee998c9570))
* **profiles:** reset of a shipped support profile drops the user's copy ([5484681](https://github.com/vvvlladimir/Encrust/commit/54846817695f1d349ba0b3ae256a4639b4ba2aa7))
* **volume:** state an infill by its cell and its density ([c69e791](https://github.com/vvvlladimir/Encrust/commit/c69e79183a36c772be91c12ec76e661371892889))
* **web:** keep the window's chords from the browser ([aea7f02](https://github.com/vvvlladimir/Encrust/commit/aea7f02a9f7c87a43336945e64029c92d64a119e))

## [0.5.0](https://github.com/vvvlladimir/Encrust/compare/v0.4.0...v0.5.0) (2026-10-20)


### ✨ New

* **app:** pick models with Cmd-click in Hollow and Drain, gizmo in ([43de445](https://github.com/vvvlladimir/Encrust/commit/43de445747ec0a63e41ae4c90a3e68c702c79a38))
* **app:** query Microsoft Store for package updates on Windows ([99a9393](https://github.com/vvvlladimir/Encrust/commit/99a93939240bdea6a1720504b256d6d8121e48b3))
* **i18n:** Add multi-language support and improve app help stylingf ([#132](https://github.com/vvvlladimir/Encrust/issues/132)) ([7a320cb](https://github.com/vvvlladimir/Encrust/commit/7a320cb8f3bcdbad5e186e3eedd40f9092e44e2b))
* **mesh:** Enhance CSG operations with exact mesh booleans and app improvements ([#136](https://github.com/vvvlladimir/Encrust/issues/136)) ([4725efd](https://github.com/vvvlladimir/Encrust/commit/4725efd7f81287615a7ab1b1b7adbf474ab30fe4))
* **printers:** Enhance printer profiles with locking and firmware settings ([#133](https://github.com/vvvlladimir/Encrust/issues/133)) ([07a5bbf](https://github.com/vvvlladimir/Encrust/commit/07a5bbf5c139114d04125845d109244863aec362))
* **profiles:** Enhance profiles and volume handling with new import features ([#131](https://github.com/vvvlladimir/Encrust/issues/131)) ([2fa83e4](https://github.com/vvvlladimir/Encrust/commit/2fa83e47248af1b9de1a1476bb1010578318e763))
* **viewport:** allow picking cut section material and surfaces ([d916754](https://github.com/vvvlladimir/Encrust/commit/d9167543d95592418fd3f34956e0593442bb67ab))


### ⚡ Faster

* Improve performance by parallelizing pseudonormal and solid preparation ([#139](https://github.com/vvvlladimir/Encrust/issues/139)) ([5757986](https://github.com/vvvlladimir/Encrust/commit/5757986253fb5b43b99c9108b223c4edf6b7a5b5))

## [0.4.0](https://github.com/vvvlladimir/Encrust/compare/v0.3.0...v0.4.0) (2026-10-16)


### ✨ New

* **app:** ship the Windows build through the Microsoft Store ([6ef7591](https://github.com/vvvlladimir/Encrust/commit/6ef7591c93c51d404883f722f9c24128179592d7))
* **orient:** prove auto-orient by trial print, one entry point for window and CLI ([#127](https://github.com/vvvlladimir/Encrust/issues/127)) ([85457e1](https://github.com/vvvlladimir/Encrust/commit/85457e186174f4b73711611180aa4373ee78fe12))


### 🐛 Fixed

* **app:** open the Windows window without a console or the VC++ runtime ([26debe8](https://github.com/vvvlladimir/Encrust/commit/26debe89d3928779dad5f8bc09b6ad23582d1cca))

## [0.3.0](https://github.com/vvvlladimir/Encrust/compare/v0.2.0...v0.3.0) (2026-10-14)


### ✨ New

* **app:** centre cutting plane on model and show network notes on hover ([c104679](https://github.com/vvvlladimir/Encrust/commit/c104679627133d809bf6d82498f278486b60db01))
* **app:** redesign UI — new layout, start page, tool rail, transform gizmo ([#120](https://github.com/vvvlladimir/Encrust/issues/120)) ([72b2ccb](https://github.com/vvvlladimir/Encrust/commit/72b2ccb2dd3c7c9c04cfcf8351308d4b2500410f))
* **network:** watch and drive printers from the window ([#124](https://github.com/vvvlladimir/Encrust/issues/124)) ([91cb985](https://github.com/vvvlladimir/Encrust/commit/91cb985c3fda7f3c4353a639e9d233664d449ff3))
* **project:** name the printer and resin by id, give own profiles ([8926757](https://github.com/vvvlladimir/Encrust/commit/89267575bdfe8d18ed4d29996401fa4678ddd859))
* **settings:** add undo to profile forms and switches to compensation ([48f029b](https://github.com/vvvlladimir/Encrust/commit/48f029b159e89b6744fa78eb131caf245fe78e60))
* **supports:** cone trunks, rafts in three styles, per-model profiles and one-drag editing ([#122](https://github.com/vvvlladimir/Encrust/issues/122)) ([a180290](https://github.com/vvvlladimir/Encrust/commit/a1802909d741923756ca68fc0e54ab7bb00ba4f2))
* **viewport:** draw ghosts for hollow, drain, and supports ([36a433c](https://github.com/vvvlladimir/Encrust/commit/36a433c1cc8c14290e91343b7c267c5c578c9e87))


### 🐛 Fixed

* **app:** exit process on macos to avoid accesskit crash ([8b67310](https://github.com/vvvlladimir/Encrust/commit/8b6731043f9fe74e1b9baebf2fd4636bf98a68f4))
* **app:** truncate long scene object names with ellipsis and tooltip ([71bee8c](https://github.com/vvvlladimir/Encrust/commit/71bee8c68aa70a739921dc322ac96199a21ba300))
* **repair:** orient by patches, cancel faces that enclose nothing, and never worsen a model ([#125](https://github.com/vvvlladimir/Encrust/issues/125)) ([9411359](https://github.com/vvvlladimir/Encrust/commit/941135988958dab2145ca9a5789d9c2b27c866bf))
* **supports:** stand supports on the raft by their flare, without a pad ([cb37b82](https://github.com/vvvlladimir/Encrust/commit/cb37b8296e183970e1ca55293f655ca4c2dc1ebd))


### ⚡ Faster

* cut and hollow model copies once, draw heavy models at levels the card can afford ([#123](https://github.com/vvvlladimir/Encrust/issues/123)) ([922b1a3](https://github.com/vvvlladimir/Encrust/commit/922b1a3e274975581db35fa7cf86b48f2728abc8))

## [0.2.0](https://github.com/vvvlladimir/Encrust/compare/v0.1.0...v0.2.0) (2026-10-08)


### ✨ New

* **app:** a progress bar runs, a message is cut, and an opened file ([3546370](https://github.com/vvvlladimir/Encrust/commit/354637038b7b3e40ccaf14f2028862f1e32f5aa9))
* **app:** a resin taken off a printer waits in the pool, and Esc leaves the Settings screen ([#117](https://github.com/vvvlladimir/Encrust/issues/117)) ([d593eb1](https://github.com/vvvlladimir/Encrust/commit/d593eb183b862eb9f12c02e827eb3b2fd3ce1f92))
* **app:** add bug report sheet and markdown generator ([0555784](https://github.com/vvvlladimir/Encrust/commit/055578446d9fe677b3dc665b23f680f46e256d17))
* **app:** add cli and web versions of app ([#6](https://github.com/vvvlladimir/Encrust/issues/6)) ([37c1c7f](https://github.com/vvvlladimir/Encrust/commit/37c1c7f705bafa2f346197aaf47fa040c683b61f))
* **app:** tool values are remembered between runs and undone on their ([bc01e94](https://github.com/vvvlladimir/Encrust/commit/bc01e94c70df2bdf7c28ac66b4f735990d3156e9))
* **core-geometry,app:** a hole is closed when it is asked for, and the ([#115](https://github.com/vvvlladimir/Encrust/issues/115)) ([6644462](https://github.com/vvvlladimir/Encrust/commit/66444623c72da83f0311868acb795da07f65923e))
* **core-volume,app,cli:** resin drains through a hole, and the hollow is seen in the viewport ([#112](https://github.com/vvvlladimir/Encrust/issues/112)) ([c8fcb9f](https://github.com/vvvlladimir/Encrust/commit/c8fcb9fdf7cac5d543b5e30236877cd83ce678a1))
* **geometry:** drop unbalanced faces and define closure by winding ([a64e356](https://github.com/vvvlladimir/Encrust/commit/a64e3562dc9a10d9bea398ec391caf8b4bcfe676))
* **project:** store plate state in projects to skip rebuilding on open ([#114](https://github.com/vvvlladimir/Encrust/issues/114)) ([1c09939](https://github.com/vvvlladimir/Encrust/commit/1c099399982849c4eb0d401efb5ef6b4d547e3e2))
* **render:** draw cut surfaces using stencil and depth passes ([71fe869](https://github.com/vvvlladimir/Encrust/commit/71fe8693cb44ffe2b306cf65c26faed236ee57a9))
* **report:** scrub network addresses and hostnames from bug reports ([dd6507a](https://github.com/vvvlladimir/Encrust/commit/dd6507aebb306201f67a2bd30e7caa8c1ffbce3e))


### 🐛 Fixed

* **app:** the cut plane is traced on the model and placed from its ([bb4fb17](https://github.com/vvvlladimir/Encrust/commit/bb4fb17a7de8820904209357a8767275bef95567))
* **app:** the window reads its own keys and the pointer belongs to the ([2b1d7a4](https://github.com/vvvlladimir/Encrust/commit/2b1d7a484649f5542a098686c1462beecb93096b))
* **cli,core-pipeline,core-slicer,format-chitu,format-anycubic:** a layer ([74e611f](https://github.com/vvvlladimir/Encrust/commit/74e611ff722eaa1b4c2ce63c08c429946fc680d3))
* **cli,core-volume,core-engine:** a stop lands inside a cavity, and a ([99c244a](https://github.com/vvvlladimir/Encrust/commit/99c244ad1b963a82ebedf9574843d6defa558a54))
* **core-analysis,core-slicer,core-plate,cli:** a report counts what is ([ba70d2b](https://github.com/vvvlladimir/Encrust/commit/ba70d2ba284244ecb2dd6c8ac4c2a1aae9564f40))
* **core-geometry:** a cut closes over the vertices and edges the plane ([47ef22f](https://github.com/vvvlladimir/Encrust/commit/47ef22f1b9644203904426a8f8f95240af03a93c))
* **core-pipeline,format-svgx,encrust-app:** a machine is offered only ([868074a](https://github.com/vvvlladimir/Encrust/commit/868074a6b46adf6e4d0fc111dbe7d76f95132d1e))
* **core-slicer,core-volume:** nothing under the plate is cut, and a ([e0a9a07](https://github.com/vvvlladimir/Encrust/commit/e0a9a070d92ff05782cbc16bfaea897ed129ecf0))
* **core-volume,app,engine:** a stretched model hollows with the wall and ([792c68d](https://github.com/vvvlladimir/Encrust/commit/792c68d5c69e6fa9abe9e572e0a01e402847d8fa))
* **core-volume,core-slicer,app:** a hollowed cavity is closed and slices ([7cdade6](https://github.com/vvvlladimir/Encrust/commit/7cdade6148b16d20116311bb38647d2a87cb4600))
* **net-sdcp,printer-link,app,cli:** a sent file can be started, and a ([#113](https://github.com/vvvlladimir/Encrust/issues/113)) ([f772046](https://github.com/vvvlladimir/Encrust/commit/f772046d95d7f47815fbeac74c4cdc1246f810ea))
* **printer-profiles,app,cli:** a resin is measured, not shipped, and a copy says where it came from ([#116](https://github.com/vvvlladimir/Encrust/issues/116)) ([6b27403](https://github.com/vvvlladimir/Encrust/commit/6b2740389c72a4ddb969fb8b278e672b3b292657))

## [0.1.0](https://github.com/vvvlladimir/Encrust/compare/v0.0.1...v0.1.0) (2026-10-02)


### 🐛 Fixed

* **ci:** pass on Windows and on every pull request ([857f698](https://github.com/vvvlladimir/Encrust/commit/857f698886574b3406abf4ca52d1da73a0e106fc))

## Changelog

Written by `release-please` from the Conventional Commit subjects on `main`; see
[CONTRIBUTING.md](CONTRIBUTING.md#commit-messages).
