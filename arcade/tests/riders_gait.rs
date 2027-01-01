//! The riders must move as they always have: over four recorded flights the
//! gait shows, tick for tick, the poses the old game showed. Only rising
//! straight up is new, and is left out: the old game had no pose for it that
//! anyone could tell from a flap, and showed that whenever a bird climbed fast.
//!
//! The fingerprints below were made by the old game's gait over the same
//! recordings, the player counted as hurt for eight ticks after its lance
//! clashes. Each line covers 600 ticks:
//! first the poses of every picture when one is drawn each tick, then when
//! pictures come at a ragged cadence (doubled, skipped, and after long stalls).
use std::fmt::Write;
use struthio::art::riders::{Gait, Move, Pose};
use struthio::fingerprint;
use struthio::sim::state::{Body, Life};
use struthio::sim::{Event, Input, State, step};

/// How long the old game's session held the jolt of a clash.
const HURT_TICKS: i64 = 8;
/// Ticks between pictures: a picture a tick, doubled pictures, and long stalls.
const RAGGED_CADENCE: [usize; 10] = [1, 1, 2, 1, 3, 6, 1, 0, 4, 9];
const WINDOW_TICKS: usize = 600;

/// The number of the drawing the old game's sheet had for a pose. The sheet had
/// one run of drawings for coming down and for touching down, one for stepping
/// off an edge and for turning round, one for a dive and for a charge, and a
/// quarter as many for running.
fn drawing(pose: Pose) -> usize {
    let one = Move::of(pose);
    let (first, poses_to_a_drawing) = match one {
        Move::Neutral => (0, 1),
        Move::Flap => (8, 1),
        Move::Impulse => (32, 1),
        Move::Glide => (44, 1),
        Move::Climb => (54, 1),
        Move::Descent => (64, 1),
        Move::BankLeft => (74, 1),
        Move::BankRight => (84, 1),
        Move::Run => (94, 4),
        Move::Takeoff => (114, 1),
        Move::Landing | Move::Touchdown => (124, 1),
        Move::AirTransition => (134, 1),
        Move::StepOff | Move::Turn => (150, 1),
        Move::Dart | Move::Charge => (162, 1),
        Move::Hit => (172, 1),
        Move::Death => (178, 1),
        Move::VerticalAscent => unreachable!("the old game had no such pose"),
    };
    first + (pose.number() - usize::from(one.span().0)) / poses_to_a_drawing
}

/// How a bird is shown: by its drawing, unless it rises straight up or the old
/// game thought that it did.
fn shown(pose: Pose, body: &Body) -> String {
    let climbs_fast = body.vy < -360 && body.vx.abs() < 140;
    if climbs_fast || Move::of(pose) == Move::VerticalAscent {
        "^".to_string()
    } else {
        drawing(pose).to_string()
    }
}

/// The poses on show: the player's, then each mounted rival's by its id.
fn poses(gait: &mut Gait, state: &State, hurt: bool) -> String {
    gait.watch(state, hurt);
    let mut line = gait
        .player()
        .map_or("-".to_string(), |pose| shown(pose, &state.player.body));
    for rival in state.actors.iter().filter(|actor| actor.life == Life::Mounted)
    {
        let pose = gait.rival(rival.id).expect("a mounted rival has a pose");
        write!(line, " {}:{}", rival.id, shown(pose, &rival.body)).unwrap();
    }
    line + "\n"
}

fn fingerprint(text: &str) -> String {
    fingerprint::fingerprint(text.as_bytes())[..16].to_string()
}

fn replay(
    name: &str,
    seed: u32,
    shielded: bool,
    frames: &[u8],
    recorded: &str,
) {
    let mut state = State::new(seed);
    let (mut steady, mut ragged) = (Gait::new(), Gait::new());
    let (mut by_the_tick, mut by_the_frame) = (String::new(), String::new());
    let (mut next_frame, mut cadence) = (0, RAGGED_CADENCE.iter().cycle());
    let mut hurt_until = -1;
    let mut recorded = recorded.lines();
    for (tick, byte) in frames.iter().enumerate() {
        if shielded {
            state.lives = state.lives.max(3);
            state.player.invulnerable = state.player.invulnerable.max(2);
        }
        let events = step(&mut state, &Input::from_byte(*byte));
        if events.iter().any(|event| matches!(event, Event::JoustClash { a, b } if *a == 0 || *b == 0)) {
            hurt_until = state.tick + HURT_TICKS;
        }
        let hurt = state.tick < hurt_until;
        by_the_tick += &poses(&mut steady, &state, hurt);
        while next_frame <= tick {
            by_the_frame += &poses(&mut ragged, &state, hurt);
            next_frame += cadence.next().unwrap();
        }
        if (tick + 1) % WINDOW_TICKS == 0 || tick + 1 == frames.len() {
            let shown = format!(
                "{} {}",
                fingerprint(&by_the_tick),
                fingerprint(&by_the_frame)
            );
            let from = tick / WINDOW_TICKS * WINDOW_TICKS;
            assert_eq!(
                Some(shown.as_str()),
                recorded.next(),
                "{name}: the poses differ in the ticks from {from}"
            );
            by_the_tick.clear();
            by_the_frame.clear();
        }
    }
    assert_eq!(
        recorded.next(),
        None,
        "{name}: the recording goes on after the flight"
    );
}

macro_rules! flights {
    ($($name:ident: seed $seed:literal, shielded $shielded:literal, $recorded:literal)+) => {$(
        #[test]
        fn $name() {
            let frames = include_bytes!(concat!("golden/", stringify!($name), ".frames"));
            replay(stringify!($name), $seed, $shielded, frames, $recorded);
        }
    )+};
}
flights! {
    climb: seed 11, shielded true, "\
0fb0d962ff8f3da9 5194975566fc2050
d245cf87b7cb5add 01d7a1e88016983e
b26bdb947563b842 67112f98092c879e
8afcc4eb68b1cb50 d918a847b3935b7d
88cad2586c8f7ebb fcd9f69b04ca76d9
1ed618711852ae0c c02cbc891278be7f
16d31a1441ceeff2 2a080852cd5f6c2b
3bc276a8e376ce3b 7dc447a5c1f3d8cf
d1982cb0f5eedc27 c9a882cee8ec6e25
6c7569e67a96e0f3 4e575a17c04a85dc
bc6fa06b82a170b2 80ac3571d6978513
2a0d66fe3124189b 077e3403aa818aa0
f5a0e5325c6ec893 758c3b6210c2b2f6
53262e1b529c19dd d6f2d45909f053a7
b6bafc0ad049cc86 7dcefadb9774169f
91afd97eba1f6c98 c6ca0382f00fd5f8
52b90eba03cece35 aad0beb017492d24
2aea1349a1fe6a43 95664fbf2e87e677
7d24c9b0d45ddf9a f1c72e3ace41322a
6b75c896120f2134 1da065a1b7d22331
e0d053e3590cf65e 47cfba23785bbf0f
d36ed1eee66066e1 e3fdde5b387a1018
4b444ecb8b7aa1a1 1de86cd2792058ff
b8fe1f9f41f82e24 85f5a77574921e7a
3cf364cc74680c8a 300856c1f627fc6e
3e54d6a75099ae2a 6727db6e1bf1cd76
6290031243f2b999 adc935706ead905e
f22dc8695cc317e2 dfc2fb79a74dd92d
e0da15d9e995f5e9 39f72fabbf21c40f
e7192fa42e4ab8f5 a38e2062c50aaacd
5b1a5dfc62d4eb82 52f8203e739a8c3b
4e2badd60352a88f c2f885d1a181ab23
c9a370e36c0abd5e 4d7a254d6292c09b
4661d4673f2d185b ab03e8bf1afa6262
2fa295e6fe1b637d 1213678a22c54258
31bbe7e6b1737ea7 e1e3d578a04e154e
6555bc0c692d9e19 bdab1beda1dff14b
3e890e135c081ced 2811ab861ec5fedc
536dcc4076ca70b2 42e141ce83bcd292
4992f10e955b307d c0800621a02467eb
ff520c4673e18527 62e92b4f77545c3c
23718acf7eb8c72b 360a290f51f34a8f
90acc5befcc3b822 f1b524529a65d92b
c0be6a9c15a0d6a0 c5679e64632dba64
3fbc97ef5d117a8b 154a42167e0bb230
63d50a8c0e7c9c85 ff85c15338036bb1
1fa006a0a689970d cbe770cd3dfa6545
"
    mortal: seed 77, shielded false, "\
b3e911746706d96b f3d312cfe88e0ad3
f5cbfb11401b2de0 40d2529aed11e117
bd973778c41c50ae e14bc2da68e937bb
c133b56f29e500f3 777c40d1f3804533
30f6f2e3bc6f0429 d7b964a33a0edaab
72c264f9aa10e5c6 5b3f8f62daf489c2
ee3b227a85afa8aa c18c693c8b6fd4d2
ddca82acd1a85df8 873516ff940b30ca
f81f7900cc8ba6e4 a4ba7842d102a652
e80182bd9bc0fd4e 606e6e8f89e1b2ba
781149999d365ada 128e73201adb66a0
7dea108d1ef3b54d 3ba400d53bf1befb
3b92c4a1a3685ff1 ce1d00c1086a0efa
22faf4444c95d469 db06dbe34ad2fdab
67bb5172195b247b f7b2dea50aa8267e
d186fd76822fb981 6bbc9ef392f8ba5c
9097cd3ad8f690c4 c19ead7961fb7d47
2c6c8ba9a6dde456 d575861d8781ff25
55e69ec22666f4d1 2be4a4df8c324e55
365624fd2daa6718 e9b9f88ee750cdc1
36d050efa38a7a9c 746270db96dace8b
ac7dec315d52f1ea c7b2e9f55dbee6cf
2b707d4776d2c98d cea353ad6f1aaa10
a00456a59305448f d26ac0cf42e94f07
e8e31a609d71f1f6 2a9c3496d8bac7f1
d0ce9c52a1592ce6 a749717c42911353
36170e4e9d02730f c375e9ada81d4df8
"
    wild: seed 2024, shielded true, "\
e1346cdac9ea5ed5 1e18168419a0c2ed
e7097641b10f5d2d fd0ca719b07dd850
9dcf672737741eec cfa68b9429b566e9
caeff2a77173cacf aaad1e6925985d60
cc8bdf466b054b8e cd260a00f3f3672d
a8f3dc62512a5894 6db45728aef48206
36b56d646018ec5e 2582a9c53c1b237a
6135224d76ebf33d 4cb38bbfd74938e2
93c5dc89a7b0ae40 a1e2a0686353cb92
e2a3777e320487eb 00426374264769bc
250d0b27b9345113 dc7d09cbaf35de33
4bc09f2728102500 48af301c00f792e9
4748fbed3c66c813 fa30f6bfb60b3962
e4ed5d8646b5b1e8 7a14583d358dd3b8
04c1672675fd3162 6574bf0cd6225b5f
9338d4b4fc226467 1e394786d2ab464d
e9fdcddb234765e7 6bc8b9cc204826f9
9e917b4f5af9d287 36e559a68c45f8a9
40e0330a1daa86f9 0de9476b5ea308d5
60a728f8dcff1432 0abac778cf499486
ea247471e65fac32 f52dfaff8f5db777
2a32ed1622fb902c fa98622655012a24
43331ddccce836df e2278b6fca5a2f56
4ad5a8fffc1c1b48 caa5d660c21950e0
a693dff75025d75d 57e993b562602b91
2b7b796b54ef8480 d3c875e2fc683ce0
5538f36d94d05395 06f008c2fdfa6915
482c30a7b079948f 5112206c39ba84db
6b9edb381ac3abb1 d8f7b00ba9969df2
59765e06caa307a0 3343f2c2b70e5c8f
c1195b42ff4e0dfb 9c95ebd8f5e3f889
f5161bf2e300c640 c0446072ec0c95ae
75004c59d0050c4d 48a904eedd291335
90beea5b88397f77 993bd050f94f433c
3cc09d56c9e80e35 3d9fa2c2a2f2eb6e
c8e06e4a0dc86f20 4a21118b01065d3f
2da791da56833eb1 8165c160d6c2d5e9
8769998bd2755b2c 7ce7ac516ed82d65
929be12c802db266 567db0fd04cb954b
00b0c66cae5ce654 9de92d29297458b6
9600f5bccf3bb023 32b92b4df0b7ff05
c559c5ccdaf0b155 ba76a462fa351f2c
28f201e743846e5c 48503ef974d14594
854a699db2bd9fff d6bbec168a5d80d3
77f980a591020bdc 13789c450e70c1d4
df440d0fae100ecb 556bd2dbe07c66ad
8df4680ee45d43b3 c7eb7052867f072a
6dd54a8b24d7e818 c9e23e1003ef3eee
97072335fe022dcf 7361a15dd509498e
1c84d96db3c493ff 3c924dba72740ab9
4ac6e33943392109 b82d6f55b3d87f98
2b98aabb1276b399 f6fc8a4cbf59062e
ee2603ada3d761ed 8ac7169dcd5a15e0
d103ec1e0d55de30 86e85c0cbfc377fc
e07a7272a373b192 f26515a0f745e4ae
72c8a91f1d02fd2f 7ce0d05e38598637
470f7a252b0fcdd2 0d3eb343aedb712a
5fbf6faadabce6db 22d3484cbb830ed6
c732c2f9670b8226 74cfeb5e8a66f5b4
93edae2e2b242e48 4507d40432b977d6
95fca0acac356276 b31793e19f284eac
3fe705c14f0ed018 3fb2e550ad378e30
b98f850ece35621e a3ec0e8d009ee177
8a958f82660cf62b ea164427cfef6d18
40ac0913fac1a812 d23b15f6399f22d2
7c2554a04955877b 59b998a6b3d275fd
1905a9e9766066c3 12452a021a97c574
f9a99b8c391cc66a b481b18f8f1c31ab
30f53e0215df79a5 02d7d5489908ba91
c7f86b77b54f6bf3 1c3fe47441bdd119
82eed81a72d6c4b6 5be804b74f511ec7
5fe086471600f9da 4e8efc7286dea637
c9d0ed987254f758 dace153db9fbc5df
0b1f435dad7380ee a6a17bc719ec8aed
619325e790417db5 c06571bb660f5fe2
159ec428fa7994f1 fe6c0fd5389c1e94
37ea7e5fe3d6a869 64478f5e7beb00cc
2433ee7b47c135c9 90d4415ba447d161
4cfc2312b44db6e0 38b96aee756bb866
22a703cf65b7f094 da0dc83ae023e5b5
3c968939dc463b62 86314720e27ce4c3
6ad5ac8fa4aef920 c01c4c9b931b8f04
f5748d3a363aff9d 55d3829bdf0e406b
87000ec3a60c97b4 721d71203d6571fe
ab32c5a2360c7514 86e9492e220b36c8
278eab64e8f72c66 d272be4a494e94ad
a09b9684179e0aba 3f9d0b2d620e63b5
ada43e0993011f53 bdc27cbb234516d7
50adb602e23ccb60 3be35409da8bb192
41e49196a2fd5840 b01bd4589895f43a
ca16dd294e645361 a63501314880549e
9ccb1df62ac68d68 8f15a550e70e34ad
4a485d6eb29c3a0d 93f72b38b580f596
d0d0a7315da29cb9 d35c273dcad0836d
6099341bffd4ddcf e6a88d5e64c6f1b1
91924929c80f10b1 3f5de3953ef2cc60
f52a0fb471268d3f eab5e7f5a6ad6cd4
2fa944aadba695dd c37e00f03628e162
565c1b5885b72f0e 73aaaab4e0c922f5
715b458614af76d7 ede1da458cdcafc5
"
    wild_mortal: seed 5, shielded false, "\
9c84cc3ec6dc9df2 2c102aa38002d06e
bf7a0adfbc641788 bb58c311d5eb21cf
e3c1f1acff1ee41b 045059d4a4ed832a
6d709a1628e6395d b4ed8af5564050c7
b8397909bb7e4270 e9387279caabedcc
9cf15763322bcdaf 0dbccd186eac35d3
8ae32dbf95d39f17 65bd368808eb6b40
c7d6293965aa99d9 da6f5b21a750367b
32881d92af35426f 1ff820e79bbe25f0
96e80edcc92ef36a 68d27cc1971676f9
74572d9624dd93c4 ae551c914f68c794
33b41940f9bdd7fd 2783adadfd2d1e47
0c2c1e7f9666e85a 653182a01f8097ef
52d5c185ccdcb1fd 981af5388501affd
8971de54202e7bcd cb9987b31c5f91c1
fdcab4a537f652c5 6b0d3f1b8b162d12
f7da7ddc3c6ba527 180bc098a42518b9
c2a449cd5122dc33 7168082494cf4eb8
18e5d585de39ed63 e7030636f31d6f09
"
}
