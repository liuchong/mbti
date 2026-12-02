use super::{PitfallCareer, TypeCareerProfile, WorkEnvironmentProfile};

pub fn career_profile_for(kind: &str) -> &'static TypeCareerProfile {
    match kind {
        "INTJ" => &INTJ_CAREER,
        "INTP" => &INTP_CAREER,
        "ENTJ" => &ENTJ_CAREER,
        "ENTP" => &ENTP_CAREER,
        "INFJ" => &INFJ_CAREER,
        "INFP" => &INFP_CAREER,
        "ENFJ" => &ENFJ_CAREER,
        "ENFP" => &ENFP_CAREER,
        "ISTJ" => &ISTJ_CAREER,
        "ISFJ" => &ISFJ_CAREER,
        "ESTJ" => &ESTJ_CAREER,
        "ESFJ" => &ESFJ_CAREER,
        "ISTP" => &ISTP_CAREER,
        "ISFP" => &ISFP_CAREER,
        "ESTP" => &ESTP_CAREER,
        "ESFP" => &ESFP_CAREER,
        _ => &INTP_CAREER,
    }
}

const INTJ_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "INTJ",
    mission_statement: "在充满噪音与短期妥协的复杂系统里，设计出可长期复利、经得起压力检验的底层架构与战略蓝图，并亲眼看见方案落地改变格局。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "低到中密度：偏好小而精的高水准异步协作，讨厌全天候无议程闲聊与频繁打断。",
        autonomy_need: "极高：给我清晰目标、约束和权责边界，把路径设计交给我，我能给出远超预期的方案。",
        feedback_cycle: "中长周期：需要足够时间推演和打磨完整架构，但希望关键节点有硬核、客观的数据验证。",
        hierarchy_tolerance: "只尊重能力与逻辑权威：对形式化头衔和拍脑袋命令天然抵触。",
        change_cadence: "接受有逻辑依据的战略演进，极度消耗于朝令夕改、缺乏复盘的混乱变动。",
    },
    recommended_career_slugs: &[
        "systems-architect",
        "corporate-strategy",
        "ai-research-engineer",
        "investment-analyst",
        "ai-product-manager",
        "quantitative-researcher",
        "design-systems-architect",
        "corporate-lawyer",
        "independent-product-maker",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "高频应酬与人情寒暄型销售",
            why_draining: "把主要精力消耗在无休止酒局、即兴客套和情绪迎合上，无法发挥深度策略与系统构建长板。",
            crafting_fix: "如果已在售前或商务线，立刻转向高客单价技术解决方案架构或大客户战略咨询，用硬核方案替代寒暄。",
        },
        PitfallCareer {
            title: "纯流程执行与机械上传下达岗",
            why_draining: "既无权优化明显低效的流程，又要每天重复手工填表与盖章，极易激发强烈厌倦与犬儒情绪。",
            crafting_fix: "用脚本或流程文档把机械环节自动化，借省出的时间主动承接一次系统重构或跨部门瓶颈诊断项目。",
        },
        PitfallCareer {
            title: "高情绪劳动的即时安抚型客服",
            why_draining: "反复处理重复性非理性宣泄且缺乏根因改进权限，会迅速耗光你的耐心并触发冷硬防御。",
            crafting_fix: "转型到客诉根因分析、质量体系改进或自助知识库架构，把个体情绪转化为可消除的流程缺陷。",
        },
        PitfallCareer {
            title: "只追当日热点的快餐娱乐营销",
            why_draining: "碎片化追风口且没有长期方法论沉淀，让你觉得努力全部在原地打转。",
            crafting_fix: "切向增长实验体系、转化归因模型或长期品牌战略定位，把流量工作升级为系统增长工程。",
        },
    ],
    as_leader: "作为领导者，你擅长确立清晰战略、淘汰无效流程并给高自驱下属极高信任；最大盲区是默认别人都看懂了你的棋局、只指出错处却吝啬肯定。刻意在关键节点讲清「为什么这么定」并及时公开认可贡献，团队战斗力会翻倍。",
    upward_management: "向上管理的核心不是迎合，而是「给结论、列备选、写风险、给倒排」。不要只抛出冰冷的否定，把不同意包装成「A 方案风险在 X，若改走 B 方案成本仅增 Y 但可避免 Z」。",
    resume_and_interview: "简历以「重构、设计、降本、提效、从 0 到 1 建立体系」为骨架，每段经历用「复杂度基线 → 核心架构取舍 → 量化长期收益」叙述。STAR 面试务必主动补足你在跨部门说服与落地协作中的具体动作，避免给面试官留下「孤傲难合作」的刻板印象。",
    negotiation_strategy: "用市场稀缺度、不可替代的系统产出和长期 ROI 谈薪，提前准备清晰的竞品对标与 90 天首期交付蓝图，把加薪变成对公司的理性投资提案。",
    career_pivot_experiments: &[
        "选一个你熟悉的垂直行业痛点，用 2 周写出 3,000 字结构化深度分析或开源微型工具并公开发布，检验市场反馈。",
        "在现公司申请兼任一次跨团队架构评审或战略专项副手，测试自己对宏观统筹的真实热情。",
        "约谈 3 位目标岗位（如策略/投资/架构）的资深从业者，专门询问他们「最无聊的 30% 日常工作是什么」。",
    ],
};

const INTP_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "INTP",
    mission_statement: "持续拆解复杂系统的底层原理，发现别人习以为常却逻辑断裂的漏洞，并用简洁优雅的模型、算法或产品创造真正长效的智力作品。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "低密度、高智商异步讨论：享受和少数能接住深度推理的人切磋，痛恨长会与形式主义。",
        autonomy_need: "极高：弹性工作节律与独立深潜时间是你产出突破性想法的前提。",
        feedback_cycle: "偏好客观可验证的实验/代码/数据反馈，抗拒主观情绪化评价。",
        hierarchy_tolerance: "极低：天然按论证质量而非职级判断对错。",
        change_cadence: "乐于探索新问题与新技术范式，但厌恶纯因组织内耗引发的无意义返工。",
    },
    recommended_career_slugs: &[
        "ai-research-engineer",
        "backend-engineer",
        "quantitative-researcher",
        "systems-architect",
        "data-scientist",
        "security-engineer",
        "game-designer",
        "university-professor",
        "independent-product-maker",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "高度标准化且严禁质疑的行政流水线",
            why_draining: "每天按固定表格照章办事且禁止改良流程，会让你迅速陷入窒息感和严重拖延。",
            crafting_fix: "引入自动化工具接管枯燥环节，同时把工作重心挪向数据分析、规则重构或工具研发。",
        },
        PitfallCareer {
            title: "高频陌生拜访与情绪施压型电销",
            why_draining: "既要不断中断思考与陌生人寒暄，又要推销逻辑上并不完美的说辞，内耗极大。",
            crafting_fix: "如果身处商业线，转去做技术咨询、量化策略支持或用专业内容吸引客户主动咨询的顾问型销售。",
        },
        PitfallCareer {
            title: "重人际协调却无技术深度的纯行政管理",
            why_draining: "大量处理请假、琐碎摩擦和情绪安抚，让你彻底脱离硬核问题求解，价值感归零。",
            crafting_fix: "明确走首席专家/研究员路线，或只带 3–6 人极客小队并配置强执行项目搭档。",
        },
        PitfallCareer {
            title: "只讲表面热闹、拒绝深究事实的公关应酬",
            why_draining: "被迫维护表面一致而吞下逻辑漏洞，长期让你觉得虚伪而疲惫。",
            crafting_fix: "转向深度科普、技术布道或数据新闻，用真实洞察而非人情话术建立影响力。",
        },
    ],
    as_leader: "作为领导者，你不微操、极度尊重专业自由，善于用精妙思路点醒卡壳的团队；但容易回避绩效冲突与进度督促。设定清晰的交付标准文档，再配一位强 J 型的执行搭档，你就能专心攻克最难的核心命题。",
    upward_management: "上级最担心你「一直研究却不知道何时交付」。主动约定阶段性里程碑，哪怕只有 70% 把握也先交一版可运行原型和已验证结论，让对方看见可见进度而非黑盒。",
    resume_and_interview: "别只写「研究了、参与了」，务必落到「定位了什么根因、设计了什么机制、带来了多少性能/准确率/收入提升」。面试中适当收敛发散细节，先给 30 秒核心结论再展开底层推导。",
    negotiation_strategy: "你往往低估自己解决疑难杂症的稀缺价值。把过去别人卡壳数周、你用优雅方案一次性根治的案例量化成节省的人力与故障损失，以此锚定高端专家薪资带。",
    career_pivot_experiments: &[
        "选定一个小众但真实的工程/研究难题，给自己设 14 天硬截止交付一个可演示 Demo，练习「完成胜过完美」。",
        "写 3 篇彻底讲透底层原理的硬核长文发在专业社区，观察吸引来的真实同频机会与合作邀约。",
        "尝试与一位擅长推广和落地收尾的搭档合作小型副业产品，验证双人互补的商业化闭环。",
    ],
};

const ENTJ_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ENTJ",
    mission_statement: "在资源受限、竞争激烈的真实战场中制定果断战略，整合顶尖人才与资本把混乱局面推向规模化胜利。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "中高密度、强结果导向：喜欢高效决策会和坦诚交锋，零容忍拖沓与互相甩锅。",
        autonomy_need: "高且追求影响半径：渴望拥有实权、预算与清晰胜负指标。",
        feedback_cycle: "短中周期强指标反馈：营收、市占、交付速度与组织成长让你持续充能。",
        hierarchy_tolerance: "能尊重更有远见与魄力的强者，但若高层庸碌犹豫，你会迅速想取而代之或另起炉灶。",
        change_cadence: "享受主动发起变革与破局扩张，对停滞不前、论资排辈的环境极度厌烦。",
    },
    recommended_career_slugs: &[
        "startup-founder",
        "corporate-strategy",
        "management-consultant",
        "investment-banker",
        "b2b-product-manager",
        "venture-capital-investor",
        "chief-operating-officer",
        "corporate-lawyer",
        "enterprise-account-executive",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "长期孤立无声、无决策权的后台资料录入",
            why_draining: "既看不到宏观胜负，又无法调动资源推动任何改变，会把你的雄心彻底憋坏。",
            crafting_fix: "立刻主动争取流程改进项目或跨部门指标分析职责，用业绩敲开业务运营与管理通道。",
        },
        PitfallCareer {
            title: "高度注重情绪慢陪伴的长期照护类岗位",
            why_draining: "要求放慢节奏不给方案只静静陪聊，容易激发你「快点解决问题」的焦躁感。",
            crafting_fix: "转向医疗机构运营管理、健康科技创业或高绩效教练，把同理转化为系统赋能。",
        },
        PitfallCareer {
            title: "纯等待上级分派任务的从属辅助岗",
            why_draining: "有责无权、只能执行自己明显不认同的缓慢决策，会引发剧烈内耗与冲突。",
            crafting_fix: "与主管重新谈定独立负责的业务子模块，哪怕规模小也要拥有端到端损益权。",
        },
        PitfallCareer {
            title: "缺乏清晰衡量标准的纯氛围维护行政",
            why_draining: "成果难以量化且大量时间花在微妙人情平衡上，令你倍感效率低下。",
            crafting_fix: "升级为组织效能、运营体系或 PMO 负责人，用清晰指标驱动组织升级。",
        },
    ],
    as_leader: "你是天生的攻坚统帅，危机越重越能迅速稳住阵脚、明确分工与奖惩；但高压下语速过快、容错过低容易吓退温和型骨干。学会区分「能力不足」与「需要安全感消化」，在推进前留出 10% 时间倾听不同声音，你将从强势管理者进化为真正令人追随的领袖。",
    upward_management: "与强势老板合作时，记住「先对齐共同战场目标，再私下呈现锋利建议」。用清晰业务收益与风险对冲说话，避免在公开场合直接挑战对方权威。",
    resume_and_interview: "突出你主导过的「逆风翻盘、从 0 到 1 建队、跨部门统筹与直接商业损益结果」。STAR 面试刻意放进一个你「听取团队反对意见后调整决策并收获更好结果」的故事，展现成熟度而非一味强硬。",
    negotiation_strategy: "直接绑定业务里程碑、期权/分红与更大职责边界谈条件，不要只盯固定月薪；展示你入职 6 个月内能撬动的真实商业增量。",
    career_pivot_experiments: &[
        "带一个 3–5 人的小规模真实商业项目（哪怕是公司边缘新业务），亲手跑通立项、招人、卖货与盈亏核算。",
        "为一家成长型中小企业做一次免费或轻量战略诊断，检验你进入咨询、投资或创业的真实手感。",
        "刻意安排每月一次向非自己专业领域的资深人士请教，训练战略盲区校验能力。",
    ],
};

const ENTP_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ENTP",
    mission_statement: "打破习以为常的行业定式，跨界拼接看似无关的想法与技术，在高速变化的赛道中点燃新范式并验证出意想不到的增长杠杆。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "高智力碰撞密度：热爱聪明人之间的自由辩论与脑暴，讨厌僵化官僚与一言堂。",
        autonomy_need: "极高：需要探索、试错与即兴调整的空间，被捆死在死板流程里效率暴跌。",
        feedback_cycle: "中短周期多假设实验：喜欢快速投放概念、观察市场和对手反应再迭代。",
        hierarchy_tolerance: "只服真正有洞见的人，喜欢把一切规则先拆开问一句「为什么必须这样」。",
        change_cadence: "越是新旧交替、充满不确定性的新领域，你越如鱼得水。",
    },
    recommended_career_slugs: &[
        "venture-capital-investor",
        "growth-marketing-lead",
        "startup-founder",
        "ai-product-manager",
        "management-consultant",
        "creative-director",
        "business-development-lead",
        "science-communicator",
        "corporate-lawyer",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "高度重复、零容错的后台稽核与单证校对",
            why_draining: "既无新意又要求日复一日核对相同字段，精力会被迅速抽干且极易疏漏。",
            crafting_fix: "把重复校验改造成自动化规则工具，争取调往新业务合规架构或商业策略岗位。",
        },
        PitfallCareer {
            title: "严格按既定脚本执行的机械客服/电销",
            why_draining: "禁止即兴应变与个性化破局，让你觉得像被锁进复读机。",
            crafting_fix: "转向大客户非标谈判、战略商务拓展（BD）或解决方案顾问。",
        },
        PitfallCareer {
            title: "长期维护老旧遗留系统的纯兜底运维",
            why_draining: "没有从 0 到 1 的创造感，整天只做保守修补，热情很快熄火。",
            crafting_fix: "争取负责新技术预研、原型孵化或增长实验平台，让强 Si 搭档负责稳态运维。",
        },
        PitfallCareer {
            title: "论资排辈、禁止提出异议的僵化传统机构",
            why_draining: "你的质疑会被解读为不合群，压抑思考会让你彻底失去灵气。",
            crafting_fix: "切入创新业务孵化部门、精品咨询工作室或早期科技创业生态。",
        },
    ],
    as_leader: "你极具魅力与启发力，总能给团队打开全新思路，让工作变得兴奋有趣；最大风险是点子太多、还没收口又开了新坑。为每个季度强行设「最多 3 个主线战役」，并给核心项目绑定一位强收尾副手，你的创意才能变成真金白银。",
    upward_management: "向上汇报时别一次性抛出 8 个发散想法让老板眼花。先收敛成「首选方案 + 一个稳妥备选」，并明确说明你的第一周落地验证动作与截止时间。",
    resume_and_interview: "用「破局、增长实验、跨界整合、新业务冷启动」串联履历，同时刻意用真实数字证明你不仅会出点子，还能把项目完整推过终点线。",
    negotiation_strategy: "争取「底薪 + 成果挂钩激励 + 探索权」的弹性薪酬包，用你撬动新渠道或解决棘手僵局的独特能力作为议价筹码。",
    career_pivot_experiments: &[
        "挑一个最吸引你的跨界新概念，在 30 天内强制完成「立项 → 找 10 个真实用户付费或深度试用 → 复盘」完整闭环，绝不半途换题。",
        "发起一个小型行业圆桌或播客对谈，用高密度交流迅速摸透目标赛道的隐性门槛。",
        "和一位 ISTJ 或 ENTJ 朋友结成项目拍档，亲身体验「你破局、TA 筑底」带来的十倍交付爽感。",
    ],
};

const INFJ_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "INFJ",
    mission_statement: "穿透表层喧嚣看清人与系统的深层趋势，用安静却坚定的洞察、写作、设计或咨询，促成真实而持久的个体觉醒与组织向善。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "低到中密度、深度一对一：享受有信任感的小组共创，极度耗竭于喧闹内耗与虚伪社交。",
        autonomy_need: "高：需要不被打扰的沉淀思考窗口，以及与个人价值观一致的工作意义。",
        feedback_cycle: "重视实质成长与真实正面影响，抗拒纯以冷酷数字压榨人性的短期考核。",
        hierarchy_tolerance: "能温和配合有原则、有远见的领导，对唯利是图或反复无常的权威会在内心迅速抽离。",
        change_cadence: "乐于推动有意义的长远演进，讨厌浅薄跟风和无休止紧急救火。",
    },
    recommended_career_slugs: &[
        "ux-researcher",
        "counseling-psychologist",
        "career-counselor",
        "organizational-development",
        "curriculum-designer",
        "content-strategist",
        "policy-researcher",
        "product-designer-uiux",
        "nonprofit-program-director",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "高压逼单与话术诱导型快销",
            why_draining: "违背内在真诚底线且高频暴露在强对抗拒绝中，会迅速引发深层道德疲惫与躯体耗竭。",
            crafting_fix: "如果仍在商业增长线，转向深度大客户咨询、用户洞察研究或真正认同其价值的品牌内容策略。",
        },
        PitfallCareer {
            title: "零人文意义且高度碎片化的纯调度催促岗",
            why_draining: "整天在繁杂催单和紧急杂事里打转，既无宏观格局又无深度连接。",
            crafting_fix: "切入体验流程再造、知识体系沉淀或团队协作机制设计，从救火员升级为系统改善者。",
        },
        PitfallCareer {
            title: "内斗激烈、崇尚零和博弈的政治化大部门",
            why_draining: "你对人际暗流过于敏感，每天吸收大量隐性敌意会迅速触发情绪关机。",
            crafting_fix: "果断选择透明扁平的精品研究/设计团队，或通过专业能力建立独立顾问议价权。",
        },
        PitfallCareer {
            title: "纯追逐浅层流量的标题党娱乐生产",
            why_draining: "被迫制造焦虑与泡沫，与你渴望深度启发他人的初心彻底背道而驰。",
            crafting_fix: "转向长周期深度专栏、课程研发、纪录片策划或研究型品牌内容。",
        },
    ],
    as_leader: "你是极具远见与温度的赋能型领导，总能看出每个人尚未发挥的潜力并营造高信任氛围；但容易因顾及他人感受推迟指出绩效问题，甚至替下属默默扛活。早一点温柔而清晰地亮出底线，反而对所有人最仁慈。",
    upward_management: "别指望老板能读懂你含蓄的暗示。把你的洞察翻译成「现象证据 → 长期风险 → 对业务的具体收益」，用安静笃定的书面方案赢得话语权。",
    resume_and_interview: "不要把「推动团队共识、挖掘深层用户动机」写得过于抽象，务必配上「洞察如何改变了产品方向、留存率、组织满意度或客户转化」。面试时大方展示你的系统框架与战略深度。",
    negotiation_strategy: "你常因不好意思开口而长期拿着低于贡献的报酬。把谈薪当成「确保自己长期健康产出、更好服务团队与用户的必要条件」，准备详实案例从容报价。",
    career_pivot_experiments: &[
        "围绕一个你长期思考的人文/产品/心理议题，连续写 6 篇深度文章或做 5 次公益咨询访谈，验证持续产出能量。",
        "在现有工作中主动申请主导一次用户深度访谈或跨团队文化诊断，观察自己是否因此进入高能心流。",
        "用业余时间旁听或系统研修咨询、体验研究或课程架构方法论，为转轨铺设专业硬凭证。",
    ],
};

const INFP_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "INFP",
    mission_statement: "忠于内心最真实的价值与审美感受，通过写作、艺术、设计、心理支持或有温度的产品，让被忽略的个体被真正看见与治愈。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "低密度、温暖真诚的小圈子：需要心理安全感，害怕公开羞辱、冰冷竞争与虚伪客套。",
        autonomy_need: "极高：自由支配创作节奏与表达方式，远比严苛打卡更能激发你的惊人灵性。",
        feedback_cycle: "需要具体、尊重本意且带有建设性的对话反馈，粗暴否定容易让你缩回壳里。",
        hierarchy_tolerance: "看重价值观契合而非等级压制，愿意为尊重人的真诚领导全力以赴。",
        change_cadence: "接受有灵魂的探索变化，讨厌被资本指标异化、日复一日毫无美感的机械劳动。",
    },
    recommended_career_slugs: &[
        "content-strategist",
        "screenwriter-storyteller",
        "illustrator-visual-artist",
        "ux-researcher",
        "counseling-psychologist",
        "product-designer-uiux",
        "brand-copywriter",
        "nonprofit-program-director",
        "exhibition-curator",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "高冲突、冷硬考核的强压催收或电销",
            why_draining: "每天正面承受愤怒与功利博弈，且违背共情本能，会迅速消耗心理能量。",
            crafting_fix: "如果身处业务前台，尽快转往客户体验研究、内容种草、品牌故事或温暖型售后赋能。",
        },
        PitfallCareer {
            title: "纯数字合规与冰冷规则审计",
            why_draining: "缺乏人文想象与个性表达空间，细节核对又非自然强项，容易自我怀疑。",
            crafting_fix: "转向企业社会责任（ESG）、隐私伦理研究或知识整理与文化传播。",
        },
        PitfallCareer {
            title: "唯效率至上、忽视个体感受的高压工厂/流水线管理",
            why_draining: "被迫扮演铁腕监工与你天性冲突，夹在老板和员工之间两头煎熬。",
            crafting_fix: "转向员工成长赋能、学习发展或独立专业创作者轨道。",
        },
        PitfallCareer {
            title: "没有审美尊严的廉价模板套改外包",
            why_draining: "每天都在制造自己都看不下去的作品，创作灵气很快枯竭。",
            crafting_fix: "打磨 3 套代表个人最高品味的原创作品集，筛选尊重原创的精品团队或独立接单。",
        },
    ],
    as_leader: "你善于尊重个体差异、激发成员的内在热情并打造极有人情味的小团队；挑战在于制定硬性规则与淘汰不合适人员。把日常流程边界交由清晰书面约定来执行，你就不必觉得「管人等于伤害人」。",
    upward_management: "遇到不认同的任务时，先冷静搞清「这是原则冲突，还是沟通误会」。学会把你的创意和顾虑与业务目标挂钩，并给自己的作品设定明确的初稿交付日。",
    resume_and_interview: "用真实代表作（文章、设计、案例、研究洞察）替自己说话。面试时不必强装外向喧哗，展现出你安静的深度洞察、真诚的表达力以及「能按期落地」的过往证据就极具杀伤力。",
    negotiation_strategy: "克服「谈钱显得俗气」的心魔。专业报酬是对原创价值和情绪精力的正当保护，先在心中锚定行业中上报价，并用书面形式冷静提出。",
    career_pivot_experiments: &[
        "选定一个最小可行创作载体（如个人专栏、插画系列、播客或独立小工具），连续 6 周每周固定交付 1 件公开作品。",
        "尝试接 2 个小型真实付费委托，提前体会「如何在客户约束与自我表达之间找到优雅平衡」。",
        "列出自己绝不妥协的 3 条职业底线与 3 项可换取现金流的可接受工作内容，停止等待虚幻的 100% 完美乌托邦。",
    ],
};

const ENFJ_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ENFJ",
    mission_statement: "看见人与组织之间隐藏的连接与潜能，用真诚的感染力、清晰愿景与温暖组织力，凝聚各方共同完成有社会与商业价值的大事。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "中高密度、高信任共创：在互相成就的团队里精力无限，独处冷清的环境容易情绪低落。",
        autonomy_need: "中高：需要影响方向、带人成长和对外沟通的广阔舞台。",
        feedback_cycle: "重视人的真实变化、口碑赞誉与团队凝聚力的持续正反馈。",
        hierarchy_tolerance: "擅长顺畅对接各层级人物，但在唯利是图、压抑沟通的文化里极度痛苦。",
        change_cadence: "乐于推动积极的组织变革与品牌进化，擅长安抚转型期人心。",
    },
    recommended_career_slugs: &[
        "organizational-development",
        "corporate-trainer-coach",
        "career-counselor",
        "brand-marketing-director",
        "executive-recruiter",
        "public-relations-lead",
        "hrbp-talent-partner",
        "consumer-product-manager",
        "k12-mentor-teacher",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "长期独自面对机器与代码的孤立后台研发",
            why_draining: "缺乏鲜活人际互动和实时情绪回馈，容易让你感到被世界隔绝。",
            crafting_fix: "如果已有技术背景，迅速转型技术布道师、研发效能教练、产品负责人或客户方案总监。",
        },
        PitfallCareer {
            title: "纯冷酷裁员与强硬对抗型合规稽查",
            why_draining: "长期站在所有人的对立面制造紧张情绪，会剧烈消耗你的情感储备。",
            crafting_fix: "把重心转向预防式文化建设、员工发展体系与双赢纠纷调解。",
        },
        PitfallCareer {
            title: "零成长反馈的机械数据标注与档案录入",
            why_draining: "既看不到人的故事，也无法施展组织影响与表达魅力。",
            crafting_fix: "申请转向团队培训带教、项目对外接口人或社区用户运营。",
        },
        PitfallCareer {
            title: "纯靠暗箱政治运作的零和博弈环境",
            why_draining: "你习惯以诚待人，若反复遭遇背刺和猜忌，会引发深度自我怀疑与失衡。",
            crafting_fix: "选择透明、看重长期声誉与客户口碑的组织，把好人缘沉淀为可带走的个人品牌。",
        },
    ],
    as_leader: "你是极具号召力的变革型领袖，总能把一盘散沙聚成有使命感的铁军；核心课题是避免「过度拯救」和替下属承担本该由他们面对的后果。学会留白、容许短期不和谐的坦诚碰撞，你的团队才能真正独立成长。",
    upward_management: "你很会照顾老板情绪，但也容易因为怕扫兴而报喜不报忧。练习在发现隐患的第一时间用「事实 + 备选解法」坦诚汇报，这会赢得更深层次的战略信任。",
    resume_and_interview: "别只强调「融洽、配合、沟通好」，务必量化「推动跨部门僵局达成协议、提升团队留存/业绩、主导大型项目从 0 到 1 破圈」的硬指标。",
    negotiation_strategy: "你习惯先考虑公司预算是否紧张，谈薪前先帮自己复盘：你带动的组织凝聚力、关键人才留存和客户信任转化值多少钱？坚定而温和地争取匹配回报。",
    career_pivot_experiments: &[
        "策划并独立主持一场 15–30 人的主题工作坊或行业分享，收集真实反馈与潜在合作需求。",
        "每周抽出 2 小时为不同行业朋友做职业或团队卡点梳理，验证自己走向教练、OD 或管理咨询的天然势能。",
        "给自己建立「下班后 1 小时不回复非紧急求助」边界实验，保护长期职业续航力。",
    ],
};

const ENFP_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ENFP",
    mission_statement: "把好奇心、想象力与对人的真诚热爱结合起来，点亮全新创意、跨界连接有趣灵魂，让枯燥世界多出鲜活可能。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "高互动、开放自由的创意团队：喜欢火花四溅的共创和多元视角，害怕死气沉沉的格子间。",
        autonomy_need: "极高：需要探索新玩法的自由度和弹性空间，严苛微操会瞬间掐灭你的创造力。",
        feedback_cycle: "偏爱充满热情与启发感的即时交流反馈，看到作品打动真实人群时能量爆棚。",
        hierarchy_tolerance: "喜欢平等开放、把员工当独立创造者而非螺丝钉的扁平组织。",
        change_cadence: "热爱新鲜变化与多样化项目组合，长期单调重复是头号天敌。",
    },
    recommended_career_slugs: &[
        "creative-director",
        "brand-copywriter",
        "consumer-product-manager",
        "podcast-media-producer",
        "user-community-lead",
        "brand-marketing-director",
        "business-development-lead",
        "career-counselor",
        "exhibition-curator",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "高度程序化、分毫不差的财务复核与税务申报",
            why_draining: "既禁止发散探索又要长时间死盯繁杂细目，会令你焦虑耗竭并频出小错。",
            crafting_fix: "如果身处财务/运营线，转往商业分析讲故事、投融资路演或市场预算创意策划。",
        },
        PitfallCareer {
            title: "孤立重复的底层流水线测试与日志排查",
            why_draining: "缺乏创意表达和鲜活人的连接，每天像在消耗生命。",
            crafting_fix: "向用户体验研究、产品经理、开发者社区布道或增长内容转型。",
        },
        PitfallCareer {
            title: "森严死板、一切照旧例执行的官僚文书岗",
            why_draining: "任何新点子都要过五道审批且永远被一句「以前不是这样」驳回。",
            crafting_fix: "寻找组织里的创新试点组、品牌公关或外部新锐工作室释放活力。",
        },
        PitfallCareer {
            title: "长期面对沉重合规条文的枯燥合同审阅",
            why_draining: "高密度条文细节快速抽空心流，使你陷入严重拖延。",
            crafting_fix: "将法商背景转为商务生态谈判、知识产权品牌开发或媒体内容制片。",
        },
    ],
    as_leader: "你能把冷冰冰的任务变成振奋人心的共同冒险，极擅发掘团队成员被埋没的天赋；短板在于后期收尾与持续追踪琐碎细节。坚持「创意发散归我，进度看板归强执行搭档」，你的团队既快乐又能打胜仗。",
    upward_management: "向上沟通时，先收敛你如泉涌的十个点子，挑出最能命中老板当前 KPI 的 1–2 个，配上清晰的「两周验证里程碑」再汇报，可靠性瞬间飙升。",
    resume_and_interview: "把你丰富的跨界经历收束成一条清晰主线：「我擅长用洞察与创意打通人与产品，并在 X 个项目中完成了完整上线与增长」。用具体留存、曝光与转化数字消除面试官对你「三分钟热度」的担忧。",
    negotiation_strategy: "不要在热情聊开心时随口答应偏低报价。面试谈薪前写下你的底线数字和三个已验证的破圈战绩，保持微笑但守住应得身价。",
    career_pivot_experiments: &[
        "选定一个你最兴奋的内容/社群/产品方向，强迫自己用「6 周不换赛道」规则交付 6 期连续产出。",
        "设计一次 20 人的小型跨界线下聚会或共创营，亲自验证你的号召力、组织力与变现潜力。",
        "每天用 15 分钟固定清理当日最讨厌的 1 件收尾小事，用极小习惯消除拖延愧疚感。",
    ],
};

const ISTJ_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ISTJ",
    mission_statement: "用精准事实、严密秩序与说到做到的长期担当，守住关键系统的质量、安全与可信度，让混乱世界拥有值得托付的基石。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "低到中密度、权责分明：喜欢清晰分工与专业配合，讨厌边界模糊和没准备的空谈会议。",
        autonomy_need: "中高：只要规则与预期明确，我能安静稳健地交付零差错成果，不需要频繁催促。",
        feedback_cycle: "看重客观、具体、基于事实与交付质量的评估，讨厌空洞画饼与朝三暮四。",
        hierarchy_tolerance: "尊重清晰制度与言行一致的专业权威，对破坏规则、偏袒关系户深感反感。",
        change_cadence: "支持有充分数据论证的稳步优化，反感拍脑袋式的激进折腾。",
    },
    recommended_career_slugs: &[
        "backend-engineer",
        "auditor-cpa",
        "risk-compliance-officer",
        "corporate-finance-cfo",
        "supply-chain-planner",
        "actuary",
        "clinical-physician",
        "qa-automation-engineer",
        "devops-sre",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "全凭即兴发挥、毫无章法的草台班子创业救火",
            why_draining: "没有目标、没有流程、承诺随时作废，会让你每天处于高度紧绷与崩溃边缘。",
            crafting_fix: "若已在早期团队，主动接手搭建基础财务、SOP、质量或供应链秩序，把混沌变成你的护城河。",
        },
        PitfallCareer {
            title: "高情绪即兴表演型娱乐直播与纯情绪营销",
            why_draining: "要求在镜头前不断制造夸张情绪与无根据噱头，极度违背你务实克制的本色。",
            crafting_fix: "切向电商货盘运营、供应链选品品控或专业干货评测，靠扎实口碑赢信任。",
        },
        PitfallCareer {
            title: "高度模糊、靠人情公关维持的非标创意提案",
            why_draining: "评判标准完全主观且频繁推翻重来，令你缺乏掌控感与确定性。",
            crafting_fix: "转向设计系统规范、项目集管理（PMO）或技术交付架构。",
        },
        PitfallCareer {
            title: "高频陌生社交应酬拓展",
            why_draining: "每天与不同陌生人尬聊寒暄迅速抽干电量。",
            crafting_fix: "专注以专业交付口碑赢得老客户长期复购的深度服务或幕后技术专家岗。",
        },
    ],
    as_leader: "你是团队最值得信赖的定海神针，公平、守信、以身作则且从不推诿责任；需注意在面对探索型新业务时，别因为风险未 100% 消除就一票否决创新，并学会把口头肯定真正说出口。",
    upward_management: "你往往默默把所有烂摊子兜住却不声张，导致功劳被看得见的人拿走。养成每周发一封 5 行简明周报的习惯：「已完成 / 拦住的隐性风险 / 下周计划」，让隐性护城河显性化。",
    resume_and_interview: "用零事故率、审计合规通过率、成本压降百分比、复杂系统如期交付记录等硬核事实构建绝对说服力。面试中额外准备 1 个「主动推动旧流程革新提效」的案例，打破刻板保守印象。",
    negotiation_strategy: "不要被动等公司「看到你的踏实自然会涨薪」。系统整理你过去一年消除的风险成本与超额承担的关键模块，结合市场薪酬分位冷静有据地提出调薪。",
    career_pivot_experiments: &[
        "利用本职积累，考取一项高含金量行业核心认证（如 CPA/精算/安全/架构）或沉淀一套可复用 SOP 模板库。",
        "主动参与一次公司新业务从 0 到 1 的合规或系统基建搭建，拓展应对不确定性的舒适圈。",
        "练习每月向跨部门做一次 10 分钟数据与风险复盘简报，放大你在组织里的专业能见度。",
    ],
};

const ISFJ_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ISFJ",
    mission_statement: "用敏锐的细节洞察、稳定可靠的行动力与发自内心的善意，在医疗、教育、服务或幕后支持中切实改善每个具体之人的处境。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "温和有序的熟人小团队：在彼此体谅、各司其职的氛围中效率惊人，惧怕公开争吵与恶意竞争。",
        autonomy_need: "中等：清晰的操作指引 + 不被粗暴催促的独立执行空间最令你安心。",
        feedback_cycle: "具体的肯定、真实被需要的感觉以及改善他人的可见结果，是最深层的动力。",
        hierarchy_tolerance: "忠诚于正直、体恤下属的领导，但在冷酷压榨、把付出当理所当然的环境里会默默内伤。",
        change_cadence: "偏好渐进、有过渡准备的稳定节奏，抗拒毫无缓冲的剧烈动荡。",
    },
    recommended_career_slugs: &[
        "nurse-care-coordinator",
        "clinical-pharmacist",
        "physical-therapist",
        "nutrition-wellness-coach",
        "k12-mentor-teacher",
        "customer-success-manager",
        "hrbp-talent-partner",
        "librarian-knowledge-manager",
        "mediator-conflict-advisor",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "高对抗、强攻击性的狼性竞标销售",
            why_draining: "每天在利益撕扯与冷硬拒绝里博弈，令你精神紧绷且毫无滋养感。",
            crafting_fix: "迅速转向大客户成功经理（CSM）、售后留存关怀或长期会员关系维护，用真诚细致赢得续费。",
        },
        PitfallCareer {
            title: "需要频频公开辩论夺权的政治化高管助理",
            why_draining: "被迫在多派利益中左右周旋且频繁背锅，极易诱发深度焦虑。",
            crafting_fix: "选择专业线独立技能岗位（医疗/教研/知识管理/质检），靠硬专业而非人情生存。",
        },
        PitfallCareer {
            title: "目标极度虚浮、天天画大饼的早期概念炒作岗",
            why_draining: "看不到对真实用户到底有什么实际用处，让你缺乏踏实感。",
            crafting_fix: "投身民生、医疗、教育、精品消费或扎实企业服务等真实刚需行业。",
        },
        PitfallCareer {
            title: "无边界全天候随叫随到的杂务大管家",
            why_draining: "因为不忍拒绝而被塞满别人的烂摊子，自己的主业成长彻底停滞。",
            crafting_fix: "梳理清晰的职责清单与服务响应 SLA，把口头求助全部转为排期工单。",
        },
    ],
    as_leader: "你是极温暖、极负责的守护型管理者，记得每个人的困难并替团队挡风雨；但千万别因为心软而替摆烂的下属熬夜擦屁股。立好规矩、温和坚定地要求对等担当，团队才会真正尊重你。",
    upward_management: "你最容易吃亏的地方是「默默多干了 30% 却一句不提，累垮了还怕添麻烦」。学会在接新任务前平静确认优先级：「我手头正在保质推进 A 和 B，如果 C 更急，我们需要把哪项延后？」",
    resume_and_interview: "把你「零差错维护、留存提升、客户满意度、流程文档沉淀」具体量化呈现，不要谦虚地说「只是配合做了些杂事」。面试时清晰说出你在复杂细节中帮团队避免过的重大损失。",
    negotiation_strategy: "把争取合理待遇视为对自己长期专业服务的正当尊重，提前查好同城同岗中位数并坚持温和但明确的薪资底线，避免因为不好意思而接受过低起薪。",
    career_pivot_experiments: &[
        "在当前工作中挑一个最常出差错的协作环节，梳理成一份人人都夸好用的图文手册或标准清单，验证知识管理与教研天赋。",
        "利用业余时间系统考取营养、康复、心理支持或项目管理等实操证书，强化可迁移硬技能。",
        "练习每周温和而清晰地拒绝 1 件不合理的额外请求，把省下的精力投资到核心专业深造。",
    ],
};

const ESTJ_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ESTJ",
    mission_statement: "把混乱无序的资源、流程与团队拉上清晰高效的工业化正轨，用高标准执行和可靠承诺交付实打实的商业成果。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "中高密度、规则透明：喜欢直接高效的务实协作，零容忍推诿敷衍与含糊其辞。",
        autonomy_need: "高：渴望明确责权利，最好直接负责一块实打实的业务盘子或交付团队。",
        feedback_cycle: "短中周期可量化指标：预算达成、交付准点率、利润率与流程提效给你最直接的成就感。",
        hierarchy_tolerance: "尊重清晰权责链和专业履历，只要标准公平透明，就能高效上下协同。",
        change_cadence: "欢迎以数据和 ROI 支撑的务实改进，讨厌不顾现实落地的空想折腾。",
    },
    recommended_career_slugs: &[
        "chief-operating-officer",
        "project-manager-pmo",
        "technical-program-manager",
        "supply-chain-planner",
        "corporate-finance-cfo",
        "b2b-product-manager",
        "logistics-dispatch-lead",
        "ecommerce-merchandising",
        "enterprise-account-executive",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "无明确产出标准、纯凭个人灵感的先锋艺术创作",
            why_draining: "既无清晰验收基准又难以规模化复制，容易让你觉得抓不住重点。",
            crafting_fix: "如果身处文创行业，立刻切向制片统筹、演艺/展览项目操盘或商业化运营。",
        },
        PitfallCareer {
            title: "纯理论思辨、十年不落地的象牙塔研究",
            why_draining: "离真实世界和可见成果太远，你的实干精力无处安放。",
            crafting_fix: "转向产学研成果转化、技术项目管理或应用型商业分析。",
        },
        PitfallCareer {
            title: "需要长时间无方向倾听情绪的心理陪伴",
            why_draining: "你本能想立刻列清单帮对方解决，被迫压抑行动冲动会非常憋闷。",
            crafting_fix: "转向组织绩效管理、HRBP 或目标导向的实战型职场教练。",
        },
        PitfallCareer {
            title: "有责无权、制度形同虚设的橡皮图章监管岗",
            why_draining: "看得见问题却没权力纠正，且规则天天被破例，极其消耗心力。",
            crafting_fix: "选择真正看重运营纪律、交付标准与损益负责制的实业或企业级服务公司。",
        },
    ],
    as_leader: "你干脆利落、标准清晰、赏罚分明，能把松散团队迅速拉出战斗力；需要刻意留意的盲区是把「你的经验路径」当成唯一正确答案。对创新型下属多问一句「你打算用什么指标验证你的新方法」，既保住了底线又留住了创造力。",
    upward_management: "你擅长把老板的抽象要求快速落成甘特图和责任人；若遇到发散型老板，提前帮对方把想法拆成「第一期可落地的最小闭环 + 所需预算与风险」，你会成为不可替代的左膀右臂。",
    resume_and_interview: "用规模数据说话：管理过多少预算/人数、把交付周期压缩了多少、把库存周转或利润率提升了多少。面试中特意准备一个「柔性说服不同意见方、兼顾团队士气」的案例，展示管理格局。",
    negotiation_strategy: "直接拿出过往降本增效与带队达标的硬成绩，争取与团队产出挂钩的绩效奖金及晋升时间表，坦荡务实、不绕弯子。",
    career_pivot_experiments: &[
        "选一块公司里长期混乱的跨部门交付链路，主动请缨用 60 天把它理顺并产出可量化的提效对比报表。",
        "尝试担任一次行业协会或大型专业会议的统筹负责人，检验你在更广阔舞台的调度与整合力。",
        "刻意找一位擅长创新发散的搭档共同负责新业务试点，练习在规则与弹性之间做动态取舍。",
    ],
};

const ESFJ_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ESFJ",
    mission_statement: "把周到细致的服务意识、强大的组织协调与真诚热络的人际连接结合起来，让团队协作如沐春风、让客户与伙伴感到被妥帖照顾。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "高互动、氛围融洽的集体环境：喜欢热热闹闹一起打胜仗，讨厌冷冰冰各自为政。",
        autonomy_need: "中等：清晰目标加上充分的人际沟通和组织协调空间，最能激发你的活力。",
        feedback_cycle: "及时真诚的感谢、客户口碑好评与团队和谐达成目标让你持续充满电。",
        hierarchy_tolerance: "适应结构清晰、礼貌互重、重视长期忠诚度的成熟组织。",
        change_cadence: "愿意配合沟通充分、照顾到大家适应节奏的有序调整，抗拒冷酷突袭式变动。",
    },
    recommended_career_slugs: &[
        "hrbp-talent-partner",
        "customer-success-manager",
        "event-experience-director",
        "hospitality-hotel-manager",
        "user-community-lead",
        "public-relations-lead",
        "executive-recruiter",
        "k12-mentor-teacher",
        "project-manager-pmo",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "全天候孤立无交流的纯后台算法/审计作业",
            why_draining: "没有鲜活人群互动与即时反馈，会让你迅速感到孤单和失去方向。",
            crafting_fix: "转向技术交付项目协调、客户培训实施或行业社区运营，把专业和人连接起来。",
        },
        PitfallCareer {
            title: "充满冷嘲热讽与尖锐辩论的零和研究团队",
            why_draining: "过度冷酷的挑刺文化容易被你感受为人身否定，迅速消耗自信与热情。",
            crafting_fix: "挑选协作友善、注重共识与客户满意的服务型或品牌型团队。",
        },
        PitfallCareer {
            title: "极度不稳定、完全没有流程边界的野蛮生长草台组",
            why_draining: "不断突发冲突却缺乏秩序和相互体谅，会让你操碎心却吃力不讨好。",
            crafting_fix: "主动把关键协作流程标准化，或加入运营成熟、尊重人际体验的品牌机构。",
        },
        PitfallCareer {
            title: "只重短期一锤子买卖、不顾口碑的强推销",
            why_draining: "被迫让客户事后失望会让你内心极度愧疚。",
            crafting_fix: "深耕依靠复购、转介绍和长期信任积累的大客户成功、精品酒店、教育或医疗健康服务。",
        },
    ],
    as_leader: "你是极具凝聚力的大家长型管理者，总能记住每个人的重要节点并把团队磨合得热气腾腾；需警惕把「大家开心」置于「明确绩效边界」之上。温和清晰地对事不对人提出高标准，反而能保护最努力的骨干不寒心。",
    upward_management: "你天然擅长理解老板在意什么并妥帖补位；切记不要为了维持表面和气而吞下明显不合理的排期，用「为了保证最终体验不打折，建议我们先保 A 再做 B」来优雅立界。",
    resume_and_interview: "把你的人际优势转化为硬邦邦的业务结果：客户续费率、活动满意度、招聘到岗率、项目零延期交付记录与口碑转介绍占比，让面试官看到你的商业含金量。",
    negotiation_strategy: "不要因为不好意思破坏谈话气氛就匆忙接受偏低条件。用温暖坚定的语气说明你带来的客户留存、组织稳定和跨部门提效价值，从容争取应得报酬。",
    career_pivot_experiments: &[
        "主导策划一次 50 人以上客户答谢会、用户沙龙或公司跨部门协作项目，检验大型体验统筹与人脉变现能力。",
        "为自己熟悉的领域建立一个小而美的垂直社群，观察你在维系高黏性信任上的天然复利。",
        "每周练习一次「不先替别人操心、先列出我本周最重要的 3 项个人核心产出」，防止隐性过劳。",
    ],
};

const ISTP_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ISTP",
    mission_statement: "深入真实技术、工具与物理现场的核心机制，用极简、精准、冷静的实战手艺拆解难题并在突发危机中一击奏效。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "低密度、少废话：给我工具、问题和真实权限，让我安静动手搞定，别开无意义的漫长对齐会。",
        autonomy_need: "极高：需要灵活掌控自己的排障与实操节奏，对微操监管本能排斥。",
        feedback_cycle: "短周期真实可验证结果：代码跑通、延迟下降、机器轰鸣启动、故障消除就是最爽的反馈。",
        hierarchy_tolerance: "只服真正懂行、手艺过硬的人，对只会写漂亮周报的空头领导毫不买账。",
        change_cadence: "面对真实突发故障与技术升级越变越冷静，但极度反感纯粹折腾人的文书流程变动。",
    },
    recommended_career_slugs: &[
        "embedded-hardware-engineer",
        "security-engineer",
        "devops-sre",
        "backend-engineer",
        "aviation-field-operations",
        "industrial-product-designer",
        "emergency-physician",
        "frontend-engineer",
        "independent-product-maker",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "全天候笑脸迎合与高情绪互动的社交公关",
            why_draining: "持续假装热络并反复揣摩微妙人情，会迅速耗尽你的心理电量。",
            crafting_fix: "如果身处售前或客户线，专注做硬核技术演示、现场部署排障或解决方案架构，让实力自己说话。",
        },
        PitfallCareer {
            title: "纯写长篇战略 PPT 却永远不碰实操的虚务岗",
            why_draining: "脱离真实工具与可检验反馈，满嘴宏大词汇让你觉得荒谬又无聊。",
            crafting_fix: "转向原型工程、实验室研发、数据工程或一线运维排障，回到「做出来就能验证」的世界。",
        },
        PitfallCareer {
            title: "重繁琐打卡考勤与密集汇报的传统行政事务",
            why_draining: "每一步都要走审批留痕且毫无技术含量，极易触发怠工与离职冲动。",
            crafting_fix: "利用自动化脚本提高效率，尽快迁移至以硬技能交付论英雄的工程/设计/现场专业岗。",
        },
        PitfallCareer {
            title: "高情绪卷入的长期心理咨询与家庭纠纷调解",
            why_draining: "面对反复情绪拉扯却不愿采取实际行动的对象，容易让你迅速抽离冷漠。",
            crafting_fix: "如果身处医疗或服务域，优先选急诊、外科、物理康复、兽医或医疗器械技术支持等硬实操分支。",
        },
    ],
    as_leader: "你在关键故障和硬仗面前从不慌乱，不废话、不画饼、给懂行的人充分自由；但平时沟通过于精简，容易让下属摸不清你在想什么。建立固定的简短同步点，该表扬时直白说一句「这次干得很漂亮」，就能收获极高的技术威望。",
    upward_management: "你最容易吃亏的是「轻松解决了致命难题却轻描淡写说没事」。学会用三句话留档战绩：「事故潜在影响 → 我定位的底层根因 → 永久修复方案」，别让低调埋没实力。",
    resume_and_interview: "少写空泛形容词，直接甩出实操硬货：系统架构图、排障战绩、开源仓库、硬件手板、性能压测前后数据。现场编码或案例实操面试是你的绝对主场。",
    negotiation_strategy: "你属于「平时话少、关键时刻没人能替代」的硬核专家，谈薪前调研清楚高阶技术专家/稀缺现场工程师的市场稀缺价，直接以解决过的疑难问题定价。",
    career_pivot_experiments: &[
        "选一个真实的工程、硬件或效率痛点，在 2 周内亲手做出一个可运行原型或开源工具，让作品替你打开机会。",
        "去一线现场（工厂、实验室、急诊/康复中心、硬件工作室）跟班观察 1 天，确认真实工作环境是否让你两眼放光。",
        "系统整理自己最拿手的 5 项硬核排障案例写成简明技术笔记，打造自带信任背书的个人名片。",
    ],
};

const ISFP_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ISFP",
    mission_statement: "用敏锐的感官直觉、独特的美学品味与安静笃定的手艺，在视觉、空间、设计、影像或生命照护中创造真实可触的美好体验。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "低密度、友善克制：需要被尊重审美空间与安静创作节奏，抗拒强势施压与公开争吵。",
        autonomy_need: "极高：自由探索质感、构图与表达方式远比僵化规则更能激发你的灵气。",
        feedback_cycle: "重视具体、细腻、发自内心的体验赞赏，看到作品或照护让人眼前一亮时最有成就感。",
        hierarchy_tolerance: "不爱争权夺势，只要领导真诚不粗暴且尊重专业边界，就能踏实专注地做到极致。",
        change_cadence: "喜欢有鲜活灵感刺激的创作节奏，厌恶机械重复又毫无美感的流水线任务。",
    },
    recommended_career_slugs: &[
        "product-designer-uiux",
        "illustrator-visual-artist",
        "brand-identity-designer",
        "documentary-filmmaker",
        "industrial-product-designer",
        "architect-spatial-designer",
        "fashion-lifestyle-stylist",
        "physical-therapist",
        "veterinarian",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "高对抗辩论型商事诉讼或强硬绩效管理",
            why_draining: "长期处于情绪对立和针锋相对的争执中，会让你身心俱疲、迅速想逃。",
            crafting_fix: "若已有相关背景，转向低调专注的幕后设计、知识产权美学保护或独立创作。",
        },
        PitfallCareer {
            title: "纯抽象宏观财务报表与无止境合规审计",
            why_draining: "远离真实感官体验与美学表达，枯燥数字规则令你提不起半分热情。",
            crafting_fix: "切入买手货盘美学、生活方式品牌策划或体验空间运营，把商业意识变成审美的护盾。",
        },
        PitfallCareer {
            title: "高噪音高频应酬的陌生电话销售",
            why_draining: "不断推销违心话术且频繁遭遇粗鲁挂断，对你的自尊和电量是双重打击。",
            crafting_fix: "转向视觉陈列、精品买手顾问或靠好作品自然吸引客户的定制工作室。",
        },
        PitfallCareer {
            title: "只追求极低成本、完全不在乎质感的山寨快消复制",
            why_draining: "每天被迫妥协品味制造粗糙产品，会彻底浇灭你的创作热情。",
            crafting_fix: "宁愿从小而精的独立项目起步，也要坚持筛选真正尊重设计品质的合作方。",
        },
    ],
    as_leader: "你以作品水准和温柔尊重服人，不摆架子、极擅给团队营造松弛的创作土壤；弱项在于面对逾期或品质不达标时不好意思强硬叫停。把评审标准提前写成客观清单和交付节点，你就能温和而坚定地守住高审美底线。",
    upward_management: "面对外行提出破坏美感的修改意见时，不要沉默吞下或生闷气。用「用户视线动线 / 转化清晰度 / 品牌调性一致」这种客观视角演示前后对比，对方更容易信服。",
    resume_and_interview: "一份干净惊艳、逻辑清晰的作品集胜过千言万语！在每个作品旁用 3 句话写清「背景约束 → 我的审美与体验取舍 → 真实上线效果」，面试只需安静从容地讲述创作细节即可打动人心。",
    negotiation_strategy: "你常把才华当作理所当然，容易在报价和谈薪时过度退让。给自己的每项定制服务或岗位设定清晰底价与修改次数边界，用专业合同代替口头不好意思。",
    career_pivot_experiments: &[
        "选定一个你最着迷的感官领域（界面、摄影、插画、空间、手作或康复），用 30 天打磨出 1 组令人惊叹的个人代表作并公开发布。",
        "尝试在独立平台或本地空间售卖一次小批量原创作品或体验服务，验证审美变现的最小闭环。",
        "给自己建立简单的作品归档与报价表习惯，让感性创作拥有稳固的商业护城河。",
    ],
};

const ESTP_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ESTP",
    mission_statement: "直面高动态、强博弈的真实商业与现场一线，凭敏锐局势嗅觉、果断行动力与超强临场应变迅速打开局面、拿下硬结果。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "高互动、节奏明快的实战团队：享受并肩打硬仗和即时反馈，痛恨冗长空谈和纸上谈兵。",
        autonomy_need: "高：需要一线临场决策权和灵活打法，被层层审批绑住手脚会彻底失去优势。",
        feedback_cycle: "极短周期强结果反馈：签单、转化飙升、危机化解、现场突破瞬间点满状态。",
        hierarchy_tolerance: "务实灵活，尊重能带队打赢仗的强者，对只讲虚礼却不敢担责的上级不屑一顾。",
        change_cadence: "局势越瞬息万变、别人越手足无措，你反而越兴奋清醒。",
    },
    recommended_career_slugs: &[
        "enterprise-account-executive",
        "startup-founder",
        "growth-marketing-lead",
        "ecommerce-merchandising",
        "real-estate-commercial-broker",
        "business-development-lead",
        "investment-banker",
        "emergency-physician",
        "event-experience-director",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "长期静坐办公室的纯学术文献与理论推演",
            why_draining: "没有真实博弈、没有即时回馈，让你坐立难安、能量无处释放。",
            crafting_fix: "如果身处研究或技术领域，迅速切往售前架构、商业化增长、技术投资或一线应急排障。",
        },
        PitfallCareer {
            title: "繁文缛节极重、半年才走完一轮审批的后台档案岗",
            why_draining: "毫无变化与胜负刺激，每天都在消耗生命与锐气。",
            crafting_fix: "主动请调至新市场开拓、应急调度或直面客户增长的业务先锋位。",
        },
        PitfallCareer {
            title: "长期沉浸在沉重细腻情绪复盘中的咨询岗",
            why_draining: "反复咀嚼抽象情绪而不采取痛快行动，会让你感到沉闷疲惫。",
            crafting_fix: "转向运动表现指导、实战谈判顾问或危机现场响应管理。",
        },
        PitfallCareer {
            title: "固定死薪、多干少干一个样的纯保守守成岗",
            why_draining: "缺乏业绩杠杆与挑战上限，很快让你觉得索然无味。",
            crafting_fix: "挑选高提成、高弹性、与真实业绩强挂钩的商业操盘或合伙人机制。",
        },
    ],
    as_leader: "你是极具个人魅力的冲锋型队长，关键时刻亲自上阵破局、极其护短且反应奇快；需刻意补足的是「打完胜仗后的系统复盘与长期风控」。给团队配上稳健的财务/流程副手，你的快打旋风才能沉淀为持久帝国。",
    upward_management: "你善于拿结果说话，但也容易因为先斩后奏让保守型老板不安。涉及高预算或大风险决策前，用 1 分钟简明同步「最坏损失边界与兜底预案」，老板会更放心地给你更大授权。",
    resume_and_interview: "用极具冲击力的真实战绩开场：拿下的标杆大单、救回的危机项目、从零撬动的渠道增量、极限周期内的成交记录。同时刻意展现你在高风险中守住合规与利润底线的冷静判断。",
    negotiation_strategy: "谈薪谈判是你的天然主场！比起死磕固定月薪，大胆把重心放到高比例业绩提成、超额分红与资源调动权上，同时在签字前仔细核对每一条兑现细则。",
    career_pivot_experiments: &[
        "挑一个真实高需求产品或服务，用 14 天不靠大预算纯靠一线陌生破冰跑出前 3 笔真实成交，验证商业嗅觉。",
        "找一位严谨的 ISTJ 或 INTJ 朋友替你审视最近一次重大计划的长期风险与现金流漏洞，练出攻守兼备的格局。",
        "记录每次高光赢单背后的可复制动作，把临场手感提炼成能教给团队的打法手册。",
    ],
};

const ESFP_CAREER: TypeCareerProfile = TypeCareerProfile {
    kind: "ESFP",
    mission_statement: "用真诚明朗的生命力、极佳的当下感受力与现场感染力，把体验、品牌、美学与人与人之间的连接变成让人真正开心难忘的鲜活时刻。",
    ideal_work_env: WorkEnvironmentProfile {
        collaboration_density: "高互动、轻松热闹、充满正向反馈的团队：和鲜活有趣的人一起做事效率翻倍。",
        autonomy_need: "中高：需要展现个人风格、现场应变与创意互动的舞台，受不了冰冷机械监管。",
        feedback_cycle: "即时直观的微笑、掌声、互动数据与现场氛围反馈让你瞬间满电。",
        hierarchy_tolerance: "喜欢平易近人、懂得欣赏活力的开放文化，害怕压抑沉闷、充满挑刺的环境。",
        change_cadence: "享受多姿多彩的项目节奏与新鲜场景，长期一成不变的枯燥任务最消耗能量。",
    },
    recommended_career_slugs: &[
        "live-host-performance-creator",
        "event-experience-director",
        "fashion-lifestyle-stylist",
        "brand-marketing-director",
        "hospitality-hotel-manager",
        "user-community-lead",
        "customer-success-manager",
        "ecommerce-merchandising",
        "consumer-product-manager",
    ],
    pitfall_careers: &[
        PitfallCareer {
            title: "独自在安静格子间长年核对枯燥法条与报表",
            why_draining: "既无感官愉悦又无人际互动，整个人很快黯淡萎靡。",
            crafting_fix: "如果身处职能后台，迅速转往员工体验活动、品牌内宣、客户接待或雇主品牌传播。",
        },
        PitfallCareer {
            title: "纯抽象、几年不见实际反馈的长周期底层研发",
            why_draining: "缺乏即时可见的真实人际回馈，难以维持长期投入动力。",
            crafting_fix: "切向产品演示体验、开发者活动运营或前端视觉交互，回到能立刻看见反馈的岗位。",
        },
        PitfallCareer {
            title: "氛围压抑、人人冷漠戒备的高压竞争部门",
            why_draining: "你对现场情绪温度极其敏感，冷漠恶意会迅速吸干你的热情。",
            crafting_fix: "优先选择消费、文旅、体验、时尚、社群、健康等天然拥抱活力与美感的行业。",
        },
        PitfallCareer {
            title: "要求严格压抑真实个性的僵化台本执行岗",
            why_draining: "你的最大王牌是真诚鲜活，一旦被强行套进僵硬模板反而丧失全部魅力。",
            crafting_fix: "争取即兴互动环节、个性化选品或真实生活化内容表达权。",
        },
    ],
    as_leader: "你能把最枯燥的项目带出节日般的凝聚力，极其懂得鼓励人、化解尴尬、点燃士气；需要补足的是提前拆解截止日期与守住预算底线。用可视化简单看板盯住每周 3 个核心里程碑，快乐与业绩完全可以兼得。",
    upward_management: "大家很喜欢和你共事，但也容易低估你的专业深度。汇报时在生动案例之外主动加上 3 个关键业务数据（转化率、复购、成本控制），立刻让人对你刮目相看。",
    resume_and_interview: "大方展现你的镜头感、现场掌控力、审美品味与高人缘，同时把每场活动、直播、门店或社群的真实增长数据和复购口碑亮出来，证明你不是只靠热闹，而是懂真生意的体验高手。",
    negotiation_strategy: "千万别因为聊得投缘就不好意思谈钱或忽略合同细节。签约前把底薪、流量/销售提成比例、版权归属与结算周期白纸黑字写清楚，再开心合作。",
    career_pivot_experiments: &[
        "围绕你最热爱的消费或生活方式主题，连续 4 周输出真实出镜体验或策划一场线下小型快闪聚会，观察自然互动与转化力。",
        "给自己配一张极简「每周收支与核心截止日」卡片，把好机会真正沉淀为可积累的现金流与个人品牌资产。",
        "找一位条理严密的运营或商务搭档，尝试「你负责前台引爆体验、TA 负责后台供应链与履约」的黄金分工。",
    ],
};
