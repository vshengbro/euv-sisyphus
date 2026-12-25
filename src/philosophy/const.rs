/// Minimum run Essence required before Eternal Recurrence ascension unlocks.
pub const ASCEND_THRESHOLD: f64 = 1500.0;

/// Interval in seconds between philosophical dilemma encounters.
pub(crate) const DILEMMA_INTERVAL_SECS: f32 = 26.0;

/// Maximum number of recent ascension runs retained in history.
pub(crate) const MAX_RUN_HISTORY: usize = 10;

/// Localized display name for the Stoicism doctrine.
pub(crate) const SCHOOL_STOIC_NAME_ZH: &str = "斯多葛";

/// Localized display name for the Absurdism doctrine.
pub(crate) const SCHOOL_ABSURD_NAME_ZH: &str = "荒诞派";

/// Localized display name for the Hedonism doctrine.
pub(crate) const SCHOOL_HEDON_NAME_ZH: &str = "享乐派";

/// Localized display name for the Nihilism doctrine.
pub(crate) const SCHOOL_NIHIL_NAME_ZH: &str = "虚无派";

/// Localized display name for the Pragmatism doctrine.
pub(crate) const SCHOOL_PRAG_NAME_ZH: &str = "实用派";

/// Localized mechanical bonus summary for Stoicism.
pub(crate) const SCHOOL_STOIC_DESC_ZH: &str = "崩盘风险-45% · 绝境稳石+0.35s · 动量缓衰";

/// Localized mechanical bonus summary for Absurdism.
pub(crate) const SCHOOL_ABSURD_DESC_ZH: &str = "高海拔倍率x1.85 · 轮回顿悟x2 · 完美步频+35%";

/// Localized mechanical bonus summary for Hedonism.
pub(crate) const SCHOOL_HEDON_DESC_ZH: &str = "暴击率+14% · 暴击倍率+1.6x · 暴击回体";

/// Localized mechanical bonus summary for Nihilism.
pub(crate) const SCHOOL_NIHIL_DESC_ZH: &str = "高危产出+55% · 跌落赠顿悟 · 恐慌做空x1.4";

/// Localized mechanical bonus summary for Pragmatism.
pub(crate) const SCHOOL_PRAG_DESC_ZH: &str = "被动产出+45% · 套利+45% · 资产折扣-12%";

/// Localized strategic trade-off note for Stoicism.
pub(crate) const SCHOOL_STOIC_TRADEOFF_ZH: &str = "代偿：暴击爆发较温和，以稳健登顶致胜";

/// Localized strategic trade-off note for Absurdism.
pub(crate) const SCHOOL_ABSURD_TRADEOFF_ZH: &str = "代偿：低海拔收益平庸，愈近奥林匹斯愈强";

/// Localized strategic trade-off note for Hedonism.
pub(crate) const SCHOOL_HEDON_TRADEOFF_ZH: &str = "代偿：体力与抓地波动更剧烈，需掌控冲刺";

/// Localized strategic trade-off note for Nihilism.
pub(crate) const SCHOOL_NIHIL_TRADEOFF_ZH: &str = "代偿：崩盘张力+25%，于深渊边缘收割暴利";

/// Localized strategic trade-off note for Pragmatism.
pub(crate) const SCHOOL_PRAG_TRADEOFF_ZH: &str = "代偿：单次推石步幅常规，靠复利与做空滚雪球";

/// Localized copy for Trolley Dilemma.
pub(crate) const DIL_TROLLEY_TITLE_ZH: &str = "哲学抉择 · 电车难题";

/// Localized description for Trolley Dilemma.
pub(crate) const DIL_TROLLEY_DESC_ZH: &str =
    "牺牲当下流动性换取永恒生产力，或坚守道义凝练黄金心流？";

/// Localized option A for Trolley Dilemma.
pub(crate) const DIL_TROLLEY_A_ZH: &str = "[Q] 功利变轨：献祭 20% 现金 → 全资产 +1 且永久产出 +10%";

/// Localized option B for Trolley Dilemma.
pub(crate) const DIL_TROLLEY_B_ZH: &str = "[E] 道义坚守：零损耗 → +1 顿悟与 14 秒黄金心流";

/// Localized copy for Epicurus Dilemma.
pub(crate) const DIL_EPICURUS_TITLE_ZH: &str = "哲学抉择 · 伊壁鸠鲁悖论";

/// Localized description for Epicurus Dilemma.
pub(crate) const DIL_EPICURUS_DESC_ZH: &str = "追求极致瞬时狂喜，还是宁静持久的复利红利？";

/// Localized option A for Epicurus Dilemma.
pub(crate) const DIL_EPICURUS_A_ZH: &str = "[Q] 狂热享乐：15秒 3x 暴击狂潮（结束后市场回调）";

/// Localized option B for Epicurus Dilemma.
pub(crate) const DIL_EPICURUS_B_ZH: &str = "[E] 宁静清欢：立刻获赠 +15% 现金红利与满体力";

/// Localized copy for Stoic Control Dilemma.
pub(crate) const DIL_STOIC_TITLE_ZH: &str = "哲学抉择 · 控制二分法";

/// Localized description for Stoic Control Dilemma.
pub(crate) const DIL_STOIC_DESC_ZH: &str = "筑起防波堤锁定市场下限，或拥抱混沌博取巨额价差？";

/// Localized option A for Stoic Control Dilemma.
pub(crate) const DIL_STOIC_A_ZH: &str = "[Q] 斯多葛护盾：30秒市场只涨不跌 · 抓地回满";

/// Localized option B for Stoic Control Dilemma.
pub(crate) const DIL_STOIC_B_ZH: &str = "[E] 拥抱混沌：20秒波动翻倍 · 套利与做空空间暴涨";

/// Localized copy for Nietzsche Dilemma.
pub(crate) const DIL_NIETZSCHE_TITLE_ZH: &str = "哲学抉择 · 尼采超人意志";

/// Localized description for Nietzsche Dilemma.
pub(crate) const DIL_NIETZSCHE_DESC_ZH: &str = "以当下的克制淬炼永恒顿悟，还是点燃即刻的权力重击？";

/// Localized option A for Nietzsche Dilemma.
pub(crate) const DIL_NIETZSCHE_A_ZH: &str = "[Q] 命运之爱：清空动量 → 永久 +1 顿悟与 +2 悲剧淬炼";

/// Localized option B for Nietzsche Dilemma.
pub(crate) const DIL_NIETZSCHE_B_ZH: &str = "[E] 权力意志：拉满动量与体力 + 立即触发共鸣暴击";

/// Localized copy for Pascal's Wager Dilemma.
pub(crate) const DIL_PASCAL_TITLE_ZH: &str = "哲学抉择 · 帕斯卡赌注";

/// Localized description for Pascal's Wager Dilemma.
pub(crate) const DIL_PASCAL_DESC_ZH: &str = "面对未知概率，押注高赔率跃迁还是锁定稳健年金？";

/// Localized option A for Pascal's Wager Dilemma.
pub(crate) const DIL_PASCAL_A_ZH: &str = "[Q] 跃迁赌注：55% 现金翻倍，45% 折损 35% 但悟 +1 顿悟";

/// Localized option B for Pascal's Wager Dilemma.
pub(crate) const DIL_PASCAL_B_ZH: &str = "[E] 稳健理性：立刻收获 14 秒被动总收益";

/// Localized copy for Zhuangzi Dilemma.
pub(crate) const DIL_ZHUANGZI_TITLE_ZH: &str = "哲学抉择 · 庄子逍遥游";

/// Localized description for Zhuangzi Dilemma.
pub(crate) const DIL_ZHUANGZI_DESC_ZH: &str = "无为而治让复利自行奔涌，或有为精进倍增每次推石？";

/// Localized option A for Zhuangzi Dilemma.
pub(crate) const DIL_ZHUANGZI_A_ZH: &str = "[Q] 无为逍遥：20秒被动产出 x3.5";

/// Localized option B for Zhuangzi Dilemma.
pub(crate) const DIL_ZHUANGZI_B_ZH: &str = "[E] 有为精进：20秒点击产出 x2.5 + 立即回满抓地";

/// Localized copy for Gods' Bargain encounter.
pub(crate) const DIL_GODS_TITLE_ZH: &str = "神谕奇遇 · 众神契约";

/// Localized description for Gods' Bargain encounter.
pub(crate) const DIL_GODS_DESC_ZH: &str = "宙斯愿以雷霆加速攀登，普罗米修斯暗授盗火复利之术。";

/// Localized option A for Gods' Bargain encounter.
pub(crate) const DIL_GODS_A_ZH: &str = "[Q] 宙斯雷贷：立即冲刺 +18% 海拔并激发黄金心流";

/// Localized option B for Gods' Bargain encounter.
pub(crate) const DIL_GODS_B_ZH: &str = "[E] 盗火余烬：永久产出 +8% 并赠 20% 现金";

/// Localized copy for Rockslide Omen encounter.
pub(crate) const DIL_ROCKSLIDE_TITLE_ZH: &str = "山岳奇遇 · 崩崖征兆";

/// Localized description for Rockslide Omen encounter.
pub(crate) const DIL_ROCKSLIDE_DESC_ZH: &str = "绝壁碎石滚落，死守陡坡可倍增奖池，或卸力保稳？";

/// Localized option A for Rockslide Omen encounter.
pub(crate) const DIL_ROCKSLIDE_A_ZH: &str = "[Q] 死守陡坡：待结算奖池 +85%，抓地消耗 -25";

/// Localized option B for Rockslide Omen encounter.
pub(crate) const DIL_ROCKSLIDE_B_ZH: &str = "[E] 筑石稳坡：抓地与体力全满 + 12 秒无崩盘护盾";

/// Localized copy for Rival Echo encounter.
pub(crate) const DIL_RIVAL_TITLE_ZH: &str = "山岳奇遇 · 宿敌回响";

/// Localized description for Rival Echo encounter.
pub(crate) const DIL_RIVAL_DESC_ZH: &str = "另一时空的西西弗斯残影与你并肩，竞速还是共鸣？";

/// Localized option A for Rival Echo encounter.
pub(crate) const DIL_RIVAL_A_ZH: &str = "[Q] 残影竞速：立即开启 7 秒泰坦冲刺 + 暴击共鸣";

/// Localized option B for Rival Echo encounter.
pub(crate) const DIL_RIVAL_B_ZH: &str = "[E] 吸收节拍：永久 +1 顿悟 + 完美步频连击 +5";

/// Localized copy for Existential Temptation encounter.
pub(crate) const DIL_TEMPT_TITLE_ZH: &str = "山岳奇遇 · 存在诱惑";

/// Localized description for Existential Temptation encounter.
pub(crate) const DIL_TEMPT_DESC_ZH: &str = "神明许你放下巨石换取横财，或直面荒诞继续推石？";

/// Localized option A for Existential Temptation encounter.
pub(crate) const DIL_TEMPT_A_ZH: &str = "[Q] 暂歇取利：清空海拔换取 25 秒复利巨额横财";

/// Localized option B for Existential Temptation encounter.
pub(crate) const DIL_TEMPT_B_ZH: &str = "[E] 拥抱荒诞：永久产出 +12% 且奖池立刻翻倍";

/// Achievement title constants.
pub(crate) const ACH_FIRST_CLIMB_TITLE: &str = "初撼命石";
/// Achievement description.
pub(crate) const ACH_FIRST_CLIMB_DESC: &str = "累计完成 10 次推石";
/// Achievement title.
pub(crate) const ACH_PERFECT_RHYTHM_TITLE: &str = "神圣步频";
/// Achievement description.
pub(crate) const ACH_PERFECT_RHYTHM_DESC: &str = "达成 5 次连续完美步频";
/// Achievement title.
pub(crate) const ACH_FLOW_AWAKENED_TITLE: &str = "黄金心流";
/// Achievement description.
pub(crate) const ACH_FLOW_AWAKENED_DESC: &str = "首次进入黄金心流态";
/// Achievement title.
pub(crate) const ACH_NEARMISS_TITLE: &str = "绝壁擎石";
/// Achievement description.
pub(crate) const ACH_NEARMISS_DESC: &str = "成功触发 1 次绝境稳石";
/// Achievement title.
pub(crate) const ACH_MARKET_WOLF_TITLE: &str = "周期猎手";
/// Achievement description.
pub(crate) const ACH_MARKET_WOLF_DESC: &str = "累计行情套利突破 500 存在点";
/// Achievement title.
pub(crate) const ACH_CONTRARIAN_TITLE: &str = "逆势先知";
/// Achievement description.
pub(crate) const ACH_CONTRARIAN_DESC: &str = "完成 3 笔以上市场交易";
/// Achievement title.
pub(crate) const ACH_SUMMIT_TITLE: &str = "奥林匹斯登顶";
/// Achievement description.
pub(crate) const ACH_SUMMIT_DESC: &str = "首次将巨石推上 100% 山顶";
/// Achievement title.
pub(crate) const ACH_RELIC_TITLE: &str = "圣物行者";
/// Achievement description.
pub(crate) const ACH_RELIC_DESC: &str = "铸造并持有至少 1 件神话圣物";
/// Achievement title.
pub(crate) const ACH_SYNERGY_TITLE: &str = "学派共鸣";
/// Achievement description.
pub(crate) const ACH_SYNERGY_DESC: &str = "同时激活至少 2 项圣物学派羁绊";
/// Achievement title.
pub(crate) const ACH_POLYMATH_TITLE: &str = "五派通儒";
/// Achievement description.
pub(crate) const ACH_POLYMATH_DESC: &str = "践行全部 5 大哲学学派立场";
/// Achievement title.
pub(crate) const ACH_ASCEND_TITLE: &str = "永恒轮回";
/// Achievement description.
pub(crate) const ACH_ASCEND_DESC: &str = "完成首次哲学飞升轮回";
/// Achievement title.
pub(crate) const ACH_LEGEND_TITLE: &str = "幸福的西西弗斯";
/// Achievement description.
pub(crate) const ACH_LEGEND_DESC: &str = "累计登顶 5 次或完成 3 次轮回";

/// Philosophical codex authors, titles, and quotes.
pub(crate) const CODEX_ENTRIES: [(&str, &str, &str); 8] = [
    (
        "阿尔贝·加缪",
        "《西西弗斯神话》",
        "登上顶峰的斗争本身足以充实人的心灵。应当想象西西弗斯是幸福的。",
    ),
    (
        "马可·奥勒留",
        "《沉思录》",
        "你对外部事件并无掌控权，唯独掌控自己的心智；认清此理，你便获得力量。",
    ),
    (
        "弗里德里希·尼采",
        "《快乐的科学》",
        "命运之爱：不仅承受必然之重，更要在永恒轮回中热烈地爱上它。",
    ),
    (
        "伊壁鸠鲁",
        "《致美诺扣斯的信》",
        "并非放纵无度带来愉悦，而是清醒的权衡使人免于匮乏后的震荡与痛楚。",
    ),
    (
        "庄周",
        "《庄子·逍遥游》",
        "乘天地之正，而御六气之辩，以游无穷者，彼且恶乎待哉。",
    ),
    (
        "塞涅卡",
        "《道德书简》",
        "受苦往往源于想象而非现实；当巨石滑落，稳住呼吸者便守住了半壁江山。",
    ),
    (
        "约翰·梅纳德·凯恩斯",
        "《通论》",
        "市场保持非理性的时间，往往长于杠杆保持偿付能力的时间；逆势者须敬畏周期。",
    ),
    (
        "威廉·詹姆斯",
        "《实用主义》",
        "观念的真理性不在云端，而在它能否在行动与复利中兑现可验证的硕果。",
    ),
];
