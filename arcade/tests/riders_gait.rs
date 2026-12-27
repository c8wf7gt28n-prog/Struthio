//! The riders must move as they always have: over four recorded flights the
//! gait shows, tick for tick, the poses the old game showed.
//!
//! The fingerprints below were made by the old game over the same recordings,
//! the player counted as hurt for eight ticks after its lance clashes. Each
//! line covers 600 ticks:
//! first the poses of every picture when one is drawn each tick, then when
//! pictures come at a ragged cadence (doubled, skipped, and after long stalls).
use std::fmt::Write;
use struthio::art::riders::{Gait, Move, Pose};
use struthio::sim::digest::sha256_hex;
use struthio::sim::state::Life;
use struthio::sim::{Event, Input, State, step};

/// How long the old game's session held the jolt of a clash.
const HURT_TICKS: i64 = 8;
/// Ticks between pictures: a picture a tick, doubled pictures, and long stalls.
const RAGGED_CADENCE: [usize; 10] = [1, 1, 2, 1, 3, 6, 1, 0, 4, 9];
const WINDOW_TICKS: usize = 600;

/// The number of the drawing the old game's sheet had for a pose. The sheet had 192 of them: one run of drawings for
/// coming down and for touching down, one for stepping off an edge and for turning round, one for a dive and for a
/// charge, and a quarter as many for running.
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
        Move::VerticalAscent => (186, 1),
    };
    first + (pose.number() - usize::from(one.span().0)) / poses_to_a_drawing
}

/// The poses on show: the player's, then each mounted rival's by its id.
fn poses(gait: &mut Gait, state: &State, hurt: bool) -> String {
    gait.watch(state, hurt);
    let mut line = gait.player().map_or("-".to_string(), |pose| drawing(pose).to_string());
    for rival in state.actors.iter().filter(|actor| actor.life == Life::Mounted) {
        let pose = gait.rival(rival.id).expect("a mounted rival has a pose");
        write!(line, " {}:{}", rival.id, drawing(pose)).unwrap();
    }
    line + "\n"
}

fn fingerprint(text: &str) -> String {
    sha256_hex(text.as_bytes())[..16].to_string()
}

fn replay(name: &str, seed: u32, shielded: bool, frames: &[u8], recorded: &str) {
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
            let shown = format!("{} {}", fingerprint(&by_the_tick), fingerprint(&by_the_frame));
            let from = tick / WINDOW_TICKS * WINDOW_TICKS;
            assert_eq!(Some(shown.as_str()), recorded.next(), "{name}: the poses differ in the ticks from {from}");
            by_the_tick.clear();
            by_the_frame.clear();
        }
    }
    assert_eq!(recorded.next(), None, "{name}: the recording goes on after the flight");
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
318728e1a76f0c1d bd393db3315e9dc9
20790a941544c927 35ac6eb7ab3a994f
4ed1d801903bb3ea f33ddfff9d67e488
c5df08339a94df7c fb9cc3c09c7ff6de
15e0f4ec0fb55c39 5ab1fa1d7233414e
df6ebab4ab5d210e bb87cd505d633f7d
7ab2850f8196bcbd cfdce394cc0ff6c5
69b9e93fead3a411 4ff5206b2ae07956
3b8fdb06494fde00 5cd5614065f59b45
e618f1c58c8dfac5 4e80885abcf8be06
f2487f355b205cd3 13e0653172083779
63bcbbd7eb6523a0 f80d3378a51fca6e
6bc8f176cd6bd80e 5a868665ecabe33c
732535b4b5a54130 3543d7d08631085f
8f878e96a058c045 47854611265d0c9f
826f0f453829b4d7 45d5b0c21ebdd7fb
ca1db72be7540485 55ee6bb46d88cc43
f2fc61c21692f798 5a01e71366963c91
e7555372969f3b47 f18d72aa3f82afde
85e55272e1cf5740 a6abc87a2c4b9b29
e3a497978827b135 17471b89ba1af2a9
52b653b5928abaf2 57908d9dce67fb0e
a4e3b9464e531fe4 2939f9e6001c65e2
cd9907044cdd748a 5eaedb6f425f99e0
6be5da1873845bb0 143a100b722f2fcd
e3e746a06f598568 d4c6e0ee5bba8b12
16634e609f073eee 7a1d90acf6d8580c
c7656448ebe2c394 edb6d9024d919f00
954fb1c9327105f0 18a210eb1307bfe4
fc08d548be7db42d 368efaf2be9b0c59
af47f5856d4ccfce 4b10b75ec79e1ae5
b4ce4501da1d6aed 7a34c62bf46c58f0
f92918cb75769e8d 7be589297803784b
2587d5523de1dbfa 9216e8cd27219bce
cca03783b631cbfc 631aeca0bbde3487
8cf0128fffa84e6b 716bbe53cd998a17
cb9b64b6b7c437c0 b34e2e286319c9c8
69ecb828d6423f60 9a386b94a90d32c0
830ef144a76ae784 e78ecd5f82195494
9481d433e2332f68 3c70f83aa5f1c57a
331c9257a75e3dca 1366bdee3abf4bfa
7168c78b19dc305b 7ab2cd577576d044
872667340698e480 4e7619436b9f9a78
6f3dfd1978150ab6 7850da7142d93767
8cd6a8106fb0486f 23b0554daea18ec9
d2c67db00c941c4f 7c123199783a5f60
c815917d9f6eea0a febfe51b70f59c26
"
    mortal: seed 77, shielded false, "\
2e7e12d157754208 5cf69def15a8c568
5a34afca67027c27 844c34fd3b672499
c57a2e601aa51387 3360cda591694c46
3487463881fb5e4c e0eb526ad7f2f90b
090924762f2266b3 c2eec24c0ef01d00
ed8aa4178ed7b64a 9ceccd5fcca6c66f
c5ed4d3a3f81aeaa 916926182b9c1088
7c0c23e2ebeeb7c8 f29e8c80ee143661
909ab75c6ac6d122 5696accb00cce470
419e1d978b08c3c7 6efb0d0ff70693f9
b4c741c822e53454 8cd1f1c0771e8f92
c268f1923d4d86d1 935908477ee764e2
ca6d928e74f06758 a73393eec824463e
da5a766950b9cf72 5ce9234f2083fb9d
abea320264d796d0 7e95f35088fe631d
d8bfb135681ee806 fac71447dd8d40f7
fda94aec110ccf13 de82ec1843154c84
41734097a0fa0d0b 67f33886aea39123
05715cdb195b53c5 5b7c4f6c53681a1e
670fbc68be799c5b dc10b833dc04ad3e
a67c6503878362e9 f34a44fe1af62d26
138c734897e54c2c 0424609499c407dd
f0fde07e5c1363ec 449e4f2c8173ae7c
1397d01401f0c880 df5e3b3dc9948e26
49d132c8f8c09d7f 390160fefad99d06
4341373a5a86d73b 8c2f5a1407553064
4639d237e6cc3c3d 542db980059fb815
"
    wild: seed 2024, shielded true, "\
8a2bb63809df8920 9df82eeb5544845f
24b0464238c922ba 201b62b9b54dcb77
238314d75713af5c 41d599c45d3d08b5
cdfa325606b75cab c8ddfb30fc07f0a1
e2476c9d49b436a9 743a940899386a2c
378e656730a93579 6ad1af836a880120
4c9d213959c7ed02 ef3e5e887bad48fc
e8474142b47b0c19 b46d62632faf7814
f4a51a172ef7934f 7027a870fbd8e843
8f3d4d91f7e8a772 6b08f9d365c05efc
f4eecec550031c59 a94e8da324c3d3a5
ef700fb9e92f8a8a 824671475e6537f0
b3d2883ad8fc76ed 280235164597f35f
357926b3c72b2c84 8ea3cc3783110677
b5af4d233ca67a9d 288fcdc7bf1c45ec
005788dc403b2ca0 f8d0cebcab90d450
3a096fff88da0cce 2316be071189ab19
d6d521acdc1d6ea9 a6f342dc03ec0199
0c695d533710e1ec 9fadd9b8bfa5c338
d5e1a6eb6b69d341 76b7301f2d613d27
12dc7a41809a9426 0b03868c035d5d67
e29831408214c825 684dfe0326a8bc7a
dc35cdc2bfc1d96c 93b974dbac4e0f4d
3501cc1379873c46 4594df54cd81c601
5e2b979fac6294c1 63a1144af71c0a9c
dbab1ccf339fb2f6 90083e9cc16fa749
861a036d2e7def04 912029624ae5c71d
b20b265254c8394d 51e43fa7148e4d55
528917409d93d80f c4b957579e6d0896
f188ce0ab50d3146 d702f47a44a23df9
1d1407b85c72b21b 5a45ae269b6e26d9
720aae78922e1a42 7f0d07a8855d15ea
dedbe2484fe61091 6e70b54dd91db43b
a6527874d1040799 8a998f3552d273d3
2894d5dbb131b53f b2a254ad5e327902
b280049424c7b262 f4c050ca3fc3f97f
799e92957f57b3ff e7bd72d38902fa66
b05ec74d563a6e14 4e663c34309b19c0
ffc024936ab17ee2 e6878aa8d7acf9c9
a5c2876ea0b81d05 8c3ef4f97d09fffe
959df423dcaf855e d00c24d0cf1a804e
6eedacb3a48cbfb3 6c02023e9d8f03f4
c490aa4ef4963c24 49eee2d71c45664f
96506d9ba844bab8 9de37978f7ba94ab
18607bdbdc10a886 76b6158ce8edbb22
f3315bd424b320cd a003cd9abec7ee2d
19a0e1f6ce4bfb67 2e4bc0531d1df283
0ef86dc7e8e1d9f2 45b6d3138edcf635
3d0acf2212ddafd9 b298e58207f8baa2
93d981d235fd0547 e9e2080232ac3843
7760e749770bee0b 30412107921d38f7
209713a6cd0393cd c3cf5e503855888b
deba47662d7587b8 6bc61ab289d36f5c
287276173a7e2a5f 0da226c6ca85db39
21c2b23cdab23f27 d083edbc9e76c329
44fb6d8a53e176f4 29453ad1ef65b93e
039d683ae8aecc7a 462ace518d13e7ad
89996db25310f0e4 fe10c19605dde773
1dd1bdb4cbfb3af5 402c3a129fba4e34
dbd1d53706720a40 c97f008b9240f940
625c73bc0d37e163 ee647d3fd1589c27
a45d324320049a98 9078a481182f7b0a
b5a012409f4c9497 188f0bf8b1afeb03
aa9aff764f1b3db1 cce30811aa412233
b3e618b6fc48721e c3cd83ef5ebaabd6
ca9247a6422a0311 ed7dee40cbd04f38
2a5c7dd3518b8895 165ba68f14cbcc0a
992de06a9d7dfc8a f9ac21d7917e610d
a8527821e39b66b5 af300b32ba8d4848
7d7cf5c68974dbc2 e10b23b51d2e1bee
823b6d958bbf50c0 7edbd98e067319ba
87bcca880c451547 62e6b57a51d18e32
3e5ff02d150489df f45816505318c09c
f3ffe3f421323da0 d4a3a45aa0e91be6
9a63d8eff2c0c1bc f23c3ffac42014a4
f6dbbccfd8d683a8 01762544eafc8405
b3df92232f6d5659 42f85561d54c6e5a
c2c195b517d6c69f acf2a952593454de
f65e73b679dda0d4 60d4ba478ca03813
a71d65293c8db36e 9f56be9cf66ecd13
bf682910d444cfd3 d2c2b98f8638f9ff
401ba4ee664c0c2c 7c82d7444fd8e83f
4d899e3d90fceb37 477430bb3a3ce8ed
59352d4080326ad5 3e6dfef565e62f50
2d49bbe19b179da3 a34295651ca3efa3
3e0a6d4b23a6991a f46122102a2f97f8
0dd0a6d58c287e9c 4f64d26a517cf78d
0365b6759c4305eb 1f03cc43f6426fbb
bbf95626e50748de c748192f034759d8
0c27c172b13d1e2f 4266510240734784
35e60f00954175cd 872c19c6ef394a88
a417817e73af8b4d 8c9dc6d72396069e
ce774965d5bc9c1b e77efe7c3dda220b
78b16f21c64f5d13 f61dcf12d9b6ef3c
ee0daab5ac18d3c6 b190fb58371398b7
c8e5f56c122893ef 9e139bdef0eb0373
ec5961bb65a515f6 3b47c0baf4325859
b96718ed9c73b37c 802f85ae9bb485e7
fd4ed5d13f13105f 76e4a5295a2352b1
0dddf97863430876 19f2b541ef558b69
"
    wild_mortal: seed 5, shielded false, "\
466cebaed6fe74a7 78b05e5ab90501a8
7fc7d96ffa8e9e55 ba38a5e18ef6e1b9
1b80945c8fa4e007 e0153214f25c8d89
4d6b8a0e09b20782 c6c6fbd6f3e7ff9b
f0a59ee0942f3cd0 ec057da7d2a13c78
1936f8e1c0474ace 28f1fb928bfbb81b
bac5bfaadf3974d6 2d8e402994d0b73a
53ddfb3bec20ae20 520f35323d9a0cb7
2e0d353d678349a6 14e25719894dc65e
ff0dd458fac5af11 727190d652e058db
62799a4c4ab77811 a4e57edc46f120c5
1ec7bad3adada077 c823a215f4f624d7
78a45ced90d3b561 092e2058ce2c9f71
7499080ee577e89e e59e5693436d11e6
755b0695d1fb4c67 5cd1441247de4c4f
42efec6817366f6f 665a5f934ca6a6ef
6f543646f3656503 03d325dae77d2868
1ef22e5399337be2 d4b3148de83d0a52
3d5baaf95c6add23 e422d6ba8fc787f9
"
}
