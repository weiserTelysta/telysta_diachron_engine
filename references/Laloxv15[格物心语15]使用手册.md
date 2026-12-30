# Laloxv15[格物心语15]使用手册

> - **源文件**：`references/Laloxv15[格物心语15]使用手册.pdf`（文字层/混合版 PDF，共 113 页）
> - **整理说明**：基于百度飞桨 `PaddleOCR-VL-1.8` 全量逐页识别结果整理排版，精简冗余 HTML 样式、保留章节层级、表格结构与逐页页码标记（`<!-- Page N -->`）；原文插图、生僻/自造字形及存疑处均显式标注 `[?存疑: ...]`，空白/分隔页标注 `*[本页为空白页/纯分隔页]*`，不静默漏页、不编造改写原意。
> - **存疑/插图页码索引**：第 62、66、67、71、112 页；空白/纯分隔页共 1 页

<!-- Page 1 -->

Laloxv15 使用手册

(格物心语迭代 15版使用手册)

文言文兼容

<!-- Page 2 -->

*[本页为空白页/纯分隔页]*

<!-- Page 3 -->

## 简介

_aloxv语:是一种兼具 表音 表意 象形 等特性 语法清晰易学 造词简单灵活
    适用各种语序并能够在音意两方面全面兼容文言文的超级辅助语言

造词:Laloxv语可以通过两个基础词根的前后音节组合成一个新词
例如:yayo( 星 )+ lalo(世界)= yalo(宇宙)
    jajo( 气 )+ nano( 土 )= jano(微尘)
    φaφo(时间)+ kvka(恒定)= φaka(永远)

借字:Laloxv语可以通过分类拟音借字从汉语中借汉字
例如:k(kako:金属分类)+ ja(汉字'钾'的拟音)= kja(钾)
    n( nφ :容器分类)+ hu(汉字'壶'的拟音)= nhu(壶)
    p( pφ :武器分类)+ ji(汉字'戟'的拟音)= pji(戟)

借词:Laloxv语可以通过分类拟音借词从其他语言中借名词//见 分类拟音借词
例如:dp(dapφ:陆战武器)+ tank(英语'坦克'的拟音)= dptank(坦克)
    sn(sanφ:装水容器)+ tank(英语'水柜'的拟音)= sntank(水柜)
    gl(galφ:乐器分类)+ gita(英语'吉他'的拟音)= glgita(吉他)

动词:Laloxv语的所有动词都是由 动词头缀+ 其他词+ 可选的语尾 转换而来
例如:a(要)+ φaφo(时间)= aφaφo(要等待)
    o(将)+ φaφo(时间)+ _y(向)= oφay(将等待*什么情况*)
    φ(曾)+ φaφo(时间)+ _w(在)= φφaw(曾花时间做*某事*)

介词:Laloxv语中的介词是由动词头缀加上动词语尾或并列助词等虚词成分构成的虚动词
例如:a_(要)+ _w(及他语尾:在)= aw(介词:要在)
    o_(将)+ _pw(涉他语尾:被)= ipw(介词:将被)
    a_(要)+ yt(并列助词:和)= ayt(介词:要与)

副词:Laloxv语的所有副词都由 其他词+ 动态标签尾 转换而来
例如:φaka(永远)+ _w(通用副词尾)= φakaw(永远地)
    huhv(连接)+ _vw(位置副词尾)= huvw(挨个地)
    nunv(内部)+ _φw(时间副词尾)= nuφw(按期地)

形容词:Laloxv语的形容词都是由 其他词+ 静态标签尾 转换而来
例如:φaka(永远)+ _y(通用形容词尾)= φakay(永恒的)
    rai( 多 )+ _qy(颜色形容词尾)= raiqy(彩色的)
    rai( 多 )+ _by(评价形容词尾)= raiby(丰富的)

借动字:Laloxv语可以通过关联拟音借动字从汉语中借动作字
例如:honr(手拿)= hohe(我手)+ na(汉字'拿'的拟音) ->替换 a 为 r= honr(手拿)
    hitl(手提)= hihu(他手)+ ti(汉字'提'的拟音) ->替换 i 为 l= hitl(手提)
    detl(脚踢)= dedi(你脚)+ ti(汉字'踢'的拟音) ->替换 i 为 l= detl(脚踢)

标注词:用来标注一个词或句节的语法属性(引用,实例,语况)的虚词(冠词)
例如:la(远指示代词)+ v(标注词尾)= lav(远引用标注词)
    lo(近指示代词)+ v(标注词尾)= lov(近引用标注词)
    ie(纵此)+ v(标注词尾)= iev(纵然)//有利语况
    ua(若此)+ v(标注词尾)= uav(假如)//假设语况
    ui(除此)+ v(标注词尾)= uiv(不仅)//排除语况

接续助词:通过不同含义的前后双元音单元组合来实现 转折 同时 因果 等关系的描述
例如:aoou(所以)= ao_(因此)+ _ou(就)= aoou(因此就)
    uiui(甚至)= ui_(除此)+ _ui(还)= uiui(除此还)
    ouou(于是)= ou_(如此)+ _ou(就)= ouou(如此就)
    ieia(但是)= ie_(纵此)+ _ia(却)= ieia(纵此却)
    iuia(可是)= iu_(虽此)+ _ia(却)= iuia(虽此却)

<!-- Page 4 -->

并列助词:依附在句节或名词后 用来标注该句节或名词为并列元素的助词
例如:yt[多选并列:相当于 ...和...和...和...]
    yj[单选并列:相当于 ...或...或...或...]
    yv[对应并列:相当于 ...是...是...是...]
    yz[无关并列:相当于 ...不是...不是...]
    ym[比弱并列:相当于 ...不如...不如...]

语气助词:在 Laloxv 语中语气助词是用来给言语添加确定性的特殊助词
例如:wma( 吗 )的确定性较小
    wba( 吧 )的确定性较大
    wsa(而已)的确定性很大
    wla( 啦 )的确定性最大
    wya( 呀 )的确定性由小转大

文言文兼容模式:Laloxv语主要通过带有注解的词义注解拟音字来兼容文言文
例如:愚 xcyyv(愚)= xcy(xicy:缺心眼的)+ yv('愚'的拟音)= xcyyv(愚)
    公 p8'gog(公)= p8'(paou:老大爷 )+ gog('公'的拟音)= p8'gog(公)
    移 vsv'yi(移)= vsv'(asvv: 移动 )+ yi('移'的拟音)= vsv'yi(移)
    山 td'san(山)= td'(tudo: 山 )+ san('山'的拟音)= td'san(山)

代词注解拟音字:使用 Laloxv 语代词缩写来注解词义的拟音字
例如:%a( la:那 )+ si('是'的拟音)= %asi(是)//%表示普通代词
    %o( lo:这 )+ yi('伊'的拟音)= %oyi(伊)
    ?e(lele:谁)+ su('孰'的拟音)= ?esu(孰)//?表示疑问代词
    !v(!没有谁)+ mo('莫'的拟音)= !vmo(莫)//!表示空代词
    *e(*我自己)+ sen('身'的拟音)= *esen(身)//*表示自代词

名词注解拟音字:使用 Laloxv 名词缩写来注解词义的注解拟音字
例如:ma'(mamo: 妈 )+ mu ('母'的拟音)= ma'mu (母)
    ta'(tato: 天 )+ tim('天'的拟音)= ta'tim(天)
    p3'(paei:男童)+ tog('童'的拟音)= p3'tog(童)//双元音可用数字表示
    d2'(daao:春天)+ cun('春'的拟音)= d2'cun(春)
    ts'(taso: 雨 )+ yv ('雨'的拟音)= ts'yv (雨)

介词注解拟音字:使用 Laloxv 语介词缩写来注解词义的注解拟音字
例如:vy(avy:到)+ ji('及'的拟音)= vyji(及)
    zw(azw:于)+ yv('於'的拟音)= zwyv(於)
    vw(avw:从)+ zi('自'的拟音)= vwzi(自)

动词注解拟音字:将动词去掉动词头缀后的前两位字符交换位置后来注解词义的注解拟音字
例如:at'(atato:飞翔)+ f3 ('飞'的拟音)= at'f3 (飞)
    og'(agoge:耳听)+ wen('闻'的拟音)= og'wen(闻)
    ic'(acicu:嘴吃)+ si ('食'的拟音)= ic'si (食)

形容词注解拟音字:通过使用部分 Laloxv 形容词缩写来注解词义的注解拟音字
例如:7q(uiqy:蓝色的)+ lan('蓝'的拟音)= 7qlan(蓝)
    4z(iezy:方形的)+ fag('方'的拟音)= 4zfag(方)
    5r(airy:五个的)+ wu ('五'的拟音)= 5rwu (五)

标注词注解拟音字:使用 Laloxv 语况标注词缩写来注解词义的注解拟音字
例如:4v(iev:纵然)+ dilig("弟令"的拟音)= 4vdilig(弟令)
    7v(uiv:不仅)+ f3te ("非特"的拟音)= 7vf3te (非特)
    7v(uiv:不仅)+ qidu ("岂独"的拟音)= 7vqidu (岂独)

语气助词注解拟音字:使用 Laloxv 语气助词缩写来注解词义的注解拟音字
例如:wm(wma:确定性较小语气)+ hu('乎'的拟音)= wmhu(乎)
    wl(wla:确定性最大语气)+ yi('矣'的拟音)= wlyi(矣)
    wy(wya:确定性转大语气)+ ye('也'的拟音)= wyye(也)

接续助词注解拟音字:使用 Laloxv 接续助词缩写来注解词义的拟音字
例如:28(aoou:因此就)+  &φ('而'的拟音)=  28&φ(而)
    41(ieia:纵此却)+  di('第'的拟音)=  41di(第)
    83(ouei:如此以)+ yog('用'的拟音)= 83yog(用)

<!-- Page 5 -->

并列助词注解拟音字:使用 Laloxv 并列助词来注解词义的注解拟音字
例如:yg(主次并列)+ ji('及'的拟音)= ygji(及)
    yj(单选并列)+ yi('抑'的拟音)= yjyi(抑)
    yk(对等并列)+ &φ('而'的拟音)= yk&φ(而)

动词头缀注解拟音字:使用 Laloxv 语动词头缀来注解词义的注解拟音字
例如:a'(a_:要)+ yv ('欲'的拟音)= a'yv (欲)
    o'(o_:将)+ jij('将'的拟音)= o'jij(将)
    u'(u_:已)+ yi ('已'的拟音)= u'yi (已)

情态变换注解拟音字:使用 Laloxv 语情态变换头缀的数字形式来注解词义的注解拟音字
例如:9'(ua:可能性极大)+ dig('定'的拟音)= 9'dig(定)
    9'(ua:可能性极大)+ bi ('必'的拟音)= 9'bi (必)
    3'(ei:可能性较小)+ huo('或'的拟音)= 3'huo(或)

关系间缀注解拟音字:使用 Laloxv 关系间缀来注解词义的注解拟音字
例如:t'(_t_:上)+ sag('上'的拟音)= t'sag(上)
    d'(_d_:下)+ xia('下'的拟音)= d'xia(下)
    m'(_m_:左)+ zuo('左'的拟音)= m'zuo(左)

<!-- Page 6 -->

## 目录

第01节 拼音.....小改 .....8
第02节 程度元音.....小改 .....9
第03节 意音基础词根.....小改 .....10
第04节 分类拟音借字.....13
第05节 分类拟音借词.....18
第06节 分类专有名词.....19
第07节 关联拟音借动字.....20
第08节 分阶段名词.....22
第09节 关系间缀.....23
第10节 标签尾缀.....24
第11节 动词头缀.....26
第12节 动词及他语尾.....大改 .....28
第13节 动词涉他语尾.....新增 .....29
第14节 名词微语义变换.....30
第15节 动词微语义变换.....32
第16节 动词情态变换.....33
第17节 名词篇.....35
第18节 代词篇.....大改 .....42
第19节 动词篇.....47
第20节 形容词篇.....49
第21节 副词篇.....56
第22节 介词篇.....重做 .....62
第23节 连词篇.....新增 .....65
第24节 并列助词篇.....小改 .....66
第25节 接续助词篇.....重做 .....67
第26节 语气助词篇.....重做 .....69
第27节 称谓助词篇.....71
第28节 叹词篇.....小改 .....72
第29节 冠词篇.....73
第30节 量词篇.....74
第31节 标注词篇.....小改 .....75
第32节 仪式化特定情况用语.....76
第33节 缩写规则.....77
第34节 读音规则.....78
第35节 语序规则.....79
第36节 比较级分组.....新增 .....80
第37节 数量表达规则.....81
第38节 颜色表达规则.....82
第39节 图形表达规则.....83
第40节 句子组织规则.....84
第41节 词性变换规则.....86

<!-- Page 7 -->

第 42 节 格物心语仿汉谚文 ..... 87
第 43 节 格物心语传统汉字 ..... 89
第 44 节 格物心语简单句 ..... 91
第 45 节 文言文兼容模式 ..... 新增 ..... 93
第 46 节 代词注解拟音字 ..... 新增 ..... 95
第 47 节 介词注解拟音字 ..... 新增 ..... 98
第 48 节 标注词注解拟音字 ..... 新增 ..... 100
第 49 节 接续助词注解拟音字 ..... 新增 ..... 102
第 50 节 并列助词注解拟音字 ..... 新增 ..... 104
第 51 节 语气助词注解拟音字 ..... 新增 ..... 105
第 52 节 语法元素注解拟音字 ..... 新增 ..... 107
第 53 节 形容词的注解 ..... 新增 ..... 108
第 54 节 副词的注解 ..... 新增 ..... 109
第 55 节 名词的注解 ..... 新增 ..... 110
第 56 节 动词的注解 ..... 新增 ..... 111
第 57 节 成语的注解 ..... 新增 ..... 112

<!-- Page 8 -->

Laloxv拼音:Laloxv语的拼音分为意音(兼表意拼音)和拟音(纯表音拼音)两种
意音:每个音节都有特定含意的拼音 //详见"意音基础词根"
例如:在意音单词 taso(雨)中
    音节 ta 的含意是'天空的'
    音节 so 的含意是'水'
拟音:音节没有特定含意的单纯拼音
    主要用来模拟声音或以模拟发音的方式从其他语言中借词
例如:&lidato(利达托)只是单纯的发音模拟
注意!为了和意音区别 拟音前必须有分类字符或者首字母大写
例如:Lidato
或者:&lidato
    &:纯拟音分类字符'&' //其他分类详见"分类拟音借字""分类拟音借词"
另外:'&'也被用来作空辅音用 空辅音与元音拼发声不变
例如:&a[a] &o[c] &e[a]

Laloxv拼音组成:不管意音还是拟音它们的拼音组成是相同的
    单元音: a[a ]  o[c ]  e[ə ]  i[i ]  u[u ]  v[ü ]  φ[e ]
    长元音:aa[a:] oo[c:] ee[ə:] ii[i:] uu[u:] vv[ü:] φφ[e:]
    双元音:eo[eo] ia[ia] ao[ao] ei[əi] ie[iə]
        ai[ai] iu[iu] ui[ui] ou[ou] ua[ua]
    辅音:l[l] x[ʃ] t[t] d[d] w[w] b[b] p[p] m[m] n[n] f[f] h[h]
        y[j] s[s] k[k] c[t] r[r] q[t] z[z] g[g] j[t] φ[e] v[v]
    空辅音:&[ ]
    充数元音: ae[aks]  oe[ost] (实在没办法 元音不够用 抓两个音节充数)
    前鼻音节: an[an ]  on[on ]  en[ən ]  in[in ]  un[un ]  vn[ün ]
    后鼻音节:ang[aŋ ] ong[oŋ ] eng[əŋ ] ing[iŋ ] ung[uəŋ] vng[üin]
    其他音节:iang[iaŋ] ian[ian] iao[iao] van[üan]
        uang[uan] uan[uan] iou[iou] uai[uai]
    伪装元音: r[a ] c[c ]  t[ə ]  l[i ]  h[u ]  k[ü ]  z[e ]
    伪装双元音: θ[eo] 1[ia]  2[ao]  3[əi]  4[iə]
        5[ai] 6[iu]  7[ui]  8[ou]  9[ua]
伪装元音替换:在意音拟音混合造词时用来划分意音拟音边界的手段就是伪装元音替换
    例如:tato(天空)+ tta(拟音借字:塔)= tattr(天空塔:末的 a 替为伪装元音 r)
        xlog(拟音借字:龙)+ nano(土) = xlognc(龙土 :末的 o 替为伪装元音 c)

拟音简写音节:专门在分类拟音借字中使用的音节简写形式

简写音节:ag<ang> og<ong> eg<eng> ig<ing> ug<ung> vg<vng>

    ij<iang> im<ian> ib<iao> vm<van>

    uj<uang> um<uan> id<iou> uh<uai>

注意!分类拟音借词的尾音节也可以使用简写音节

例如:xBeijing的尾音节可以简写成 xBejig

最后注意!Laloxv拼音中用到了怪异字符' $ \varphi' $

如果遇到' $ \varphi' $不方便使用情况用' $ \' $代替

<!-- Page 9 -->

## 第 2 节 程度元音

<table><tr><td>程度</td><td>元音</td><td>:eo</td><td>ia</td><td>ao</td><td>ei</td><td>ie</td><td>ai</td><td>iu</td><td>ui</td><td>ou</td><td>ua</td><td>ae</td><td>oe</td><td>iang</td><td>ian</td><td>uan</td><td>uang</td></tr><tr><td></td><td>数字</td><td>:0</td><td>1</td><td>2</td><td>3</td><td>4</td><td>5</td><td>6</td><td>7</td><td>8</td><td>9</td><td>任意</td><td>多少</td><td>一点</td><td>一些</td><td>许多</td><td>无数</td></tr><tr><td></td><td>颜色</td><td>:空</td><td>白</td><td>红</td><td>橙</td><td>黄</td><td>绿</td><td>青</td><td>蓝</td><td>紫</td><td>黑</td><td>任意</td><td>多少</td><td>浅灰</td><td>灰色</td><td>褐色</td><td>深褐</td></tr><tr><td></td><td>程度</td><td>:不</td><td>只</td><td>稍</td><td>略</td><td>次</td><td>常</td><td>较</td><td>很</td><td>更</td><td>最</td><td>任意</td><td>多少</td><td>轻微</td><td>普通</td><td>超级</td><td>无限</td></tr><tr><td></td><td>阶段</td><td>:准</td><td>始</td><td>初</td><td>早</td><td>前</td><td>中</td><td>后</td><td>晚</td><td>末</td><td>终</td><td>任意</td><td>多少</td><td></td><td></td><td></td><td></td></tr></table>

程度元音:Laloxv语中用来表示 数量 颜色 程度 阶段 的一组复合元音
注意!程度元音只能镶嵌在单词中使用 不能单独使用
例如:tai(高) lou(更大) uito(蓝天) siery(四十个) φaua(最终)
表数量:通过镶嵌到数量形容词中来表示数量
例如:b(百位)+ ai(5)+ ry(数量形容词尾)= bairy(五百个)
    s(十位)+ ao(2)+ ry(数量形容词尾)= saory(二十个)
表颜色:通过镶嵌到颜色形容词中或与名词组词来表示颜色
例如:ao(红)+ qy(颜色形容词尾)= aoqy(红色的)
    ui(蓝)+ tato(天空)= uito(蓝天)
    ai(绿)+ saso( 水 )= aiso(绿水)
表程度:通过镶嵌到形容词中或借由形容词组词来表示程度
例如:t(高)+ ua(最)= tua(最高)
    y(远)+ eo(不)= yeo(不远)
    l(大)+ ui(很)= lui(很大)
    tua(最高)+ dado(大地)= tuado(最高峰)
    lui(很大)+ y(通用形容词尾)= luiy(很大的)
表阶段:通过以词尾的方式和名词组词来表示阶段
例如:φaφo(时间)+ ua(终)= φaua(最终)
    φaφo(时间)+ ia(始)= φaia(最初)
    vavo( 人 )+ ao(初)= vaao(幼儿)

<!-- Page 10 -->

## 第 3 节 意音基础词根

意音基础词根:Laloxv 语中用来造词的最基础的单词
例如:lalo(世界) tvta(共同) wuwv(正面) lφ(机器) tai(高)
注意!双音节基础词根的前后音节辅音相同并且前后音节元音按 a-o-e-i-u-v-a 顺序
例如:lalo lole leli lilu lulv lvla
    世界 我身 你身 他身 物体 整体
注意!单音节基础词根的元音为 φ[ɑ]或是程度元音
例如: lφ lai liu lui lou lua
    机器 高 很高 更高 极高 最高
注意!拥有相同辅音的一组基础词根同属一个词族
例如:lilu lalo lole leli lilu lulv lvla lai lφ
    身体 世界 我身 你身 他身 物体 整体 广阔 机器
注意!拥有相同元音的一组基础词根同属一个词型
例如:lalo xaxo tato dado wawo babo nano fafo
    世界 生命 天空 大地 现实 记忆 土 风
注意!两个形名意思相反的词族称为关联词族
例如:L 词族和 X 词族就是一对关联词族
基础词根造词:分别取两个基础词根的前后音节合成一个新词
例如:tato(天空)+ saso( 水 )= taso( 雨 )
    ruv(重复)+ dudv(底部)= rudv( 层 )
    vavo( 人 )+ lvla(范围)= vala(国家)
注意!单音节基础词根可以直接用于造词
例如:dado(地上)+ lφ(机器)= dalφ ( 车 )
    lφ(机器) + vφ(座位)= lφvφ (机座)
    tai(高) + tato(天空)= taito(高空)
词根扩充造词:通过在一个单词的前或后添加基础词根音节扩充为一个新词
例如:taso(雨)+ tato(天空)= tasoto(雨天)
    tasoto(雨天)+ wawo(情况)= tasotowo(雨天情况)
    dado(大地)+ rudv( 层 )= darudv(地层)
    fufv(分离)+ darudv(地层)= fudarudv(分离地层)
注意!多数基础词根都有主次两个词义在造词时看情况使用
例如:fafo(风,流)+ qaqo(光,景)= faqo(流景:车窗外流动的风景)
象形:其实 Laloxv 语不止是表音文字也是一种象形文字
    L(像站直的身体) T(像头) D(像脚印) W(像脸) G(像耳)
    J(像鼻子) S(像舌头) Q(像眼睛) Z(像眼皮) K(像牙齿)
    C(像嘴) H(像手掌:不信并拢手掌自己看是不是一个 H)
    只要根据每个词族首字母的象形就可知道每个词族的意义
    这样背基础词根是不是很容易

<!-- Page 11 -->

意音基础词根表： //元音"ai"代表程度元音

<table><tr><td>L词族&gt;lilu</td><td>lalo</td><td>lole</td><td>leli</td><td>lilu</td><td>lulv</td><td>lvla</td><td>lai</td><td>lφ</td></tr><tr><td>主词义：</td><td>身</td><td>世界</td><td>我身</td><td>你身</td><td>他身</td><td>物体</td><td>整体</td><td>大</td></tr><tr><td>次词义：</td><td>主干</td><td>空间</td><td></td><td></td><td></td><td>物</td><td>范围</td><td>广</td></tr></table>

X词族>xixu xaxo xoxe xexi xixu xuxv xvxa xai xφ

<table><tr><td>x词族&gt; xixu</td><td>xaxo</td><td>xoxe</td><td>xexi</td><td>xixu</td><td>xuxv</td><td>xvxa</td><td>xai</td><td>xφ</td></tr><tr><td>主词义：</td><td>胸</td><td>生命</td><td>我心</td><td>你心</td><td>他心</td><td>中心</td><td>局部</td><td>小</td></tr><tr><td>次词义：</td><td>器官</td><td>生物</td><td></td><td></td><td></td><td>中性</td><td>区域</td><td>狭</td></tr></table>

<table><tr><td>T词族&gt;titu</td><td>tato</td><td>tote</td><td>teti</td><td>titu</td><td>tutv</td><td>tvta</td><td>tai</td><td>tφ</td></tr><tr><td>主词义：</td><td>头</td><td>天空</td><td>我头</td><td>你头</td><td>他头</td><td>顶部</td><td>共同</td><td>高 房屋</td></tr><tr><td>次词义：</td><td>顶端</td><td>空中</td><td></td><td></td><td></td><td>高级</td><td>组织</td><td>高 建筑</td></tr></table>

D词族> didu dado dode dedi didu dudv dvda dai dφ

<table><tr><td>主词义：</td><td>脚</td><td>大地</td><td>我脚</td><td>你脚</td><td>他脚</td><td>底部</td><td>基本</td><td>低</td><td>道路</td></tr><tr><td>次词义：</td><td>底端</td><td>地上</td><td></td><td></td><td></td><td>基础</td><td>单元</td><td>矮</td><td>交通</td></tr></table>

w词族> wiwu wawo wowe wewi wiwu wuwv wvwa wai wφ

<table><tr><td>主词义：</td><td>脸</td><td>现实</td><td>我脸</td><td>你脸</td><td>他脸</td><td>正面</td><td>直接</td><td>浅</td><td>图像</td></tr><tr><td>次词义：</td><td>前面</td><td>情况</td><td></td><td></td><td></td><td>相符</td><td>标记</td><td>薄</td><td>显示</td></tr></table>

B词族> bibu babo bobe bebi bibu bubv bvba bai  bφ

<table><tr><td>主词义：</td><td>背</td><td>记忆</td><td>我背</td><td>你背</td><td>他背</td><td>反面</td><td>间接</td><td>深</td><td>文本</td></tr><tr><td>次词义：</td><td>后面</td><td>经历</td><td></td><td></td><td></td><td>相反</td><td>信息</td><td>厚</td><td>记录</td></tr></table>

P词族> pipu papo pope pepi pipu pupv pvpa pai pφ

<table><tr><td>主词义：</td><td>膀</td><td>父</td><td>我膀</td><td>你膀</td><td>他膀</td><td>右面</td><td>输出</td><td>强</td><td>武器</td></tr><tr><td>次词义：</td><td>粗端</td><td>男性</td><td></td><td></td><td></td><td>阳极</td><td>力量</td><td>快</td><td>武装</td></tr></table>

<table><tr><td>M词族&gt; mimu</td><td>mamo</td><td>mome</td><td>memi</td><td>mimu</td><td>mumv</td><td>mvma</td><td>mai</td><td>mφ</td></tr><tr><td>主词义：</td><td>臂</td><td>母</td><td>我臂</td><td>你臂</td><td>他臂</td><td>左面</td><td>输入</td><td>弱</td></tr><tr><td>次词义：</td><td>细端</td><td>女性</td><td></td><td></td><td></td><td>阴极</td><td>感知</td><td>慢</td></tr></table>

N词族> ninu nano none neni ninu nunv nvna nai nφ

<table><tr><td>主词义：</td><td>腹</td><td>土</td><td>我腹</td><td>你腹</td><td>他腹</td><td>内部</td><td>相同</td><td>重</td><td>容器</td></tr><tr><td>次词义：</td><td>空腔</td><td>粉末</td><td></td><td></td><td></td><td>实质</td><td>类型</td><td>贵</td><td>储存</td></tr></table>

<table><tr><td>F词族&gt; fifu fafo fofe fefi fifu fufv fvfa fai fφ</td></tr></table>

<table><tr><td>主词义：</td><td>肤</td><td>风</td><td>我肤</td><td>我肤</td><td>他肤</td><td>外部</td><td>不同</td><td>轻</td><td>衣服</td></tr><tr><td>次词义：</td><td>皮膜</td><td>流动</td><td></td><td></td><td></td><td>表面</td><td>名称</td><td>贱</td><td>服装</td></tr></table>

Y词族> yiyu yayo yoye yeyi yiyu yuyv yvya yai yφ

<table><tr><td>主词义：</td><td>指</td><td>星</td><td>我指</td><td>你指</td><td>他指</td><td>分支</td><td>指向</td><td>远</td><td>按键</td></tr><tr><td>次词义：</td><td>肢体</td><td>一点</td><td></td><td></td><td></td><td>分离</td><td>方向</td><td>长</td><td>控制</td></tr></table>

H词族>hihu haho hohe hehi hihu huhv hvha hai hφ

<table><tr><td>主词义： 手 电 我手 你手 他手 连接 关系 近 手柄次词义： 关节 闪光 连续 距离 短 工具</td></tr></table>

<!-- Page 12 -->

S词族> sisu saso sose sesi sisu susv svsa sai sφ

<table><tr><td>主词义：</td><td>舌</td><td>水</td><td>我舌</td><td>你舌</td><td>他舌</td><td>软体</td><td>变化</td><td>软</td><td>规则</td></tr><tr><td>次词义：</td><td>肉</td><td>液体</td><td></td><td></td><td></td><td>可变</td><td>过程</td><td>易</td><td>游戏</td></tr></table>

<table><tr><td>K词族&gt; kiku</td><td>kako</td><td>koke</td><td>keki</td><td>kiku</td><td>kukv</td><td>kvka</td><td>kai</td><td>kφ</td></tr><tr><td>主词义：</td><td>牙</td><td>金</td><td>我牙</td><td>你牙</td><td>他牙</td><td>固体</td><td>恒定</td><td>硬</td></tr><tr><td>次词义：</td><td>骨</td><td>金属</td><td></td><td></td><td></td><td>固定</td><td>标准</td><td>难</td></tr></table>

<table><tr><td>Q词族&gt; qiqu</td><td>qaqo</td><td>qoqe</td><td>qeqi</td><td>qiqu</td><td>quqv</td><td>qvqa</td><td>qai</td><td>qφ</td></tr><tr><td>主词义：</td><td>眼睛</td><td>光</td><td>我眼</td><td>你眼</td><td>他眼</td><td>通透</td><td>开放</td><td>明 镜</td></tr><tr><td>次词义：</td><td>孔</td><td>景象</td><td></td><td></td><td></td><td>空虚</td><td>自由</td><td>净 观测</td></tr></table>

<table><tr><td>Z词族&gt;</td><td>zizu</td><td>zazo</td><td>zoze</td><td>zezi</td><td>zizu</td><td>zuzv</td><td>zvza</td><td>zai</td><td>zφ</td></tr><tr><td>主词义：</td><td>眼皮</td><td>影</td><td>我脸</td><td>你脸</td><td>他脸</td><td>阻碍</td><td>封闭</td><td>暗</td><td>门</td></tr><tr><td>次词义：</td><td>唇</td><td>隐性</td><td></td><td></td><td></td><td>饱和</td><td>限制</td><td>污</td><td>防护</td></tr></table>

R词族> riru raro rore rerì riru rurv rvra rai rφ

<table><tr><td>主词义：</td><td>头发</td><td>木</td><td>我发</td><td>你发</td><td>他发</td><td>群体</td><td>数量</td><td>多</td><td>塑料</td></tr><tr><td>次词义：</td><td>毛</td><td>植物</td><td>想法</td><td>想法</td><td>想法</td><td>重复</td><td>程度</td><td>密集</td><td>材料</td></tr></table>

<table><tr><td>C词族&gt; cicu</td><td>caco</td><td>coce</td><td>ceci</td><td>cicu</td><td>cucv</td><td>cvca</td><td>cai</td><td>cφ</td></tr><tr><td>主词义：</td><td>嘴</td><td>火</td><td>我嘴</td><td>你嘴</td><td>他嘴</td><td>缺口</td><td>负量</td><td>少</td></tr><tr><td>次词义：</td><td>开口</td><td>危险</td><td></td><td></td><td></td><td>空缺</td><td>需求</td><td>稀疏</td></tr></table>

<table><tr><td>G词族&gt; gigu</td><td>gago</td><td>goge</td><td>gegi</td><td>gigu</td><td>gugv</td><td>gvga</td><td>gai</td><td>gφ</td><td></td></tr><tr><td>主词义：</td><td>耳</td><td>声</td><td>我耳</td><td>你耳</td><td>他耳</td><td>旁边</td><td>模糊</td><td>宽</td><td>语言</td></tr><tr><td>次词义：</td><td>两侧</td><td>情感</td><td></td><td></td><td></td><td>次要</td><td>可能</td><td>粗</td><td>表达</td></tr></table>

<table><tr><td>J词族&gt; jiju jajo joje jeji jiju jujv jvja jai jφ主词义：鼻 气 我鼻 你鼻 他鼻 中间 精确 窄 标尺次词义：尖端 感觉 主要 目标 细 测量</td></tr></table>

Φ词族> φiφu φaφo φoφe φeφi φiφu φuφv φvφa φai φφ

<table><tr><td>Φ词族&gt; φiφu φaφo φoφe φeφi φiφu φuφv φvφa φai φφ</td></tr><tr><td>主词义： 脐 时间 我脐 你脐 他脐 源头 开端 新 意义</td></tr><tr><td>次词义： 凹窝 周期 性格 性格 性格 产生 原因 幼 信仰</td></tr></table>

V词族> vivu vavo vove vevi vivu vuvv vvva vai vφ

<table><tr><td>主词义：</td><td>胯</td><td>人</td><td>我胯</td><td>你胯</td><td>他胯</td><td>位置</td><td>末端</td><td>旧</td><td>座位</td></tr><tr><td>次词义：</td><td>角落</td><td>职业</td><td>生殖</td><td>生殖</td><td>生殖</td><td>存在</td><td>结果</td><td>老</td><td>站点</td></tr></table>

<!-- Page 13 -->

分类拟音借字:Laloxv 语中专门用来从汉字中借字的借字工具
结构:由一个不发音的分类字符加一个拟音音节组成(灵感:汉字偏旁+表音字)
例如:xyv(鱼)= x(xaxo:生命)+ yv(汉字'鱼'的拟音)=xyv(鱼)
tta(塔)= t(tɕ:建筑    )+ ta(汉字'塔'的拟音)=tta(塔)
拟音借字造词:分类拟音借字可以用来造词
合字造词:分类拟音借字与分类拟音借字组合造词
例如:ckao(烤)+ xyv(鱼)= ckaoyv(烤鱼)
ljya(角)+ xyv(鱼)= xjyayv(角鱼)
&tamo(纯拟音:喀麽)+ xyv(鱼)= xtamoyv(喀麽鱼)
混合造词:意音基础词根与分类拟音借字混合造词
例如:tato(天空)+ rsu(树)= tarsu ->替换元音 u 为 h= tarsh(天空树)
she(河)+ saso(水)= sheso ->替换元音 o 为 c= shesc(河水)
注意!为了区分混合造词中意音和拟音
意音和拟音结合处后每个元音必须换为伪装元音
a -> d    例如:tai + tta ->替换 a 为 r= taittr(高塔    )
o -> c    例如:sjyo+ saso->替换 o 为 c= sjyosc(酒水    )
e -> t    例如:qci + fofe->替换 e 为 t= qcift (赤肤    )
i -> l    例如:kako+ lsi ->替换 i 为 l= kalsl (金属丝)
u -> j    例如:zazo+ zgui->替换 u 为 h= zazgjh(影鬼    )
v -> z    例如:ɕɑɕo+ xyv ->替换 v 为 k= ɕayxk (时间鱼)
另外:在一些不会混淆的情况下可以不替换为伪装元音
例如:saso(水的)+ d(下的)+ dceg(城)= saddceg(水下城)

## 分类拟音借字表：

## L:形体

<table><tr><td>ldim</td><td>lxim</td><td>lmim</td><td>lyum</td><td>lfag</td><td>llig</td><td>lli</td><td>lsi</td><td>lpim</td><td>llun</td><td>lkuh</td><td>lka</td></tr><tr><td>点</td><td>线</td><td>面</td><td>圆</td><td>方</td><td>菱</td><td>粒</td><td>丝</td><td>片</td><td>轮</td><td>块</td><td>卡</td></tr><tr><td>lheg</td><td>lsu</td><td>lhu</td><td>lbo</td><td>lwan</td><td>ljib</td><td>lzu</td><td>lqid</td><td>lzuu</td><td>lban</td><td>lhan</td><td>lgum</td></tr><tr><td>横</td><td>竖</td><td>弧</td><td>波</td><td>弯</td><td>角</td><td>珠</td><td>球</td><td>柱</td><td>板</td><td>环</td><td>管</td></tr><tr><td>lzog</td><td>ldui</td><td>lpai</td><td>llie</td><td>ldui</td><td>lsuu</td><td>llim</td><td>lxie</td><td>ldai</td><td>lqum</td><td>lkuj</td><td></td></tr><tr><td>纵</td><td>队</td><td>排</td><td>列</td><td>堆</td><td>束</td><td>链</td><td>斜</td><td>带</td><td>圈</td><td>框</td><td></td></tr><tr><td>机器</td><td>lce</td><td>lzou</td><td>lcum</td><td>ljim</td><td>ltig</td><td>lji</td><td>lqi</td><td>lxie</td><td>lyi</td><td>lbib</td><td></td></tr><tr><td></td><td>车</td><td>舟</td><td>船</td><td>舰</td><td>艇</td><td>机</td><td>器</td><td>械</td><td>仪</td><td>表</td><td></td></tr></table>

## 机器

## x:生物

<table><tr><td rowspan="10">x.主物</td><td>xnib</td><td>xqve</td><td>xge</td><td>xji</td><td>xyaa</td><td>xyan</td><td>xdio</td><td>xyig</td><td>xyao</td><td>xhe</td><td>xfeg</td><td>xpeg</td><td>xlum</td><td>x&amp;e</td><td>x&amp;ou</td><td>xya</td></tr><tr><td>鸟</td><td>雀</td><td>鸽</td><td>鸡</td><td>鸭</td><td>雁</td><td>雕</td><td>鹰</td><td>鹞</td><td>鹤</td><td>凤</td><td>鹏</td><td>鸾</td><td>鹅</td><td>鸥</td><td>鸦</td></tr><tr><td>xsou</td><td>xhu</td><td>xli</td><td>xgou</td><td>xbao</td><td>xmao</td><td>xsi</td><td>xlag</td><td>xzu</td><td>xhou</td><td>xyum</td><td>xcai</td><td></td><td></td><td></td><td></td></tr><tr><td>兽</td><td>狐</td><td>狸</td><td>狗</td><td>豹</td><td>猫</td><td>狮</td><td>狼</td><td>猪</td><td>猴</td><td>猿</td><td>豺</td><td></td><td></td><td></td><td></td></tr><tr><td>xyv</td><td>xsa</td><td>xjig</td><td>xlii</td><td>xman</td><td>xyao</td><td>xni</td><td>x&amp;ee</td><td>xxun</td><td>xtun</td><td>xwa</td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>鱼</td><td>鲨</td><td>鲸</td><td>鲤</td><td>鳗</td><td>鳐</td><td>鲵</td><td>鳄</td><td>鲟</td><td>豚</td><td>蛙</td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>xcog</td><td>xyi</td><td>xwen</td><td>xyin</td><td>xfog</td><td>xqv</td><td>xxia</td><td>xxie</td><td>xxe</td><td>xse</td><td>xluo</td><td>xbag</td><td>xfu</td><td>xjib</td><td>xmag</td><td>xxi</td></tr><tr><td>虫</td><td>蚁</td><td>蚊</td><td>蝇</td><td>蜂</td><td>蛆</td><td>虾</td><td>蟹</td><td>蝎</td><td>蛇</td><td>螺</td><td>蚌</td><td>蝠</td><td>蛟</td><td>蟒</td><td>蜥</td></tr><tr><td>xma</td><td>xniu</td><td>xyag</td><td>xsu</td><td>xtu</td><td>xqvm</td><td>xxog</td><td>xhuu</td><td>xlu</td><td>xlv</td><td>xlig</td><td>xlin</td><td>xlog</td><td>xgui</td><td></td><td></td></tr><tr><td>马</td><td>牛</td><td>羊</td><td>鼠</td><td>兔</td><td>犬</td><td>熊</td><td>虎</td><td>鹿</td><td>驴</td><td>羚</td><td>麟</td><td>龙</td><td>龟</td><td></td><td></td></tr><tr><td rowspan="6">器官组织</td><td>xrou</td><td>xbib</td><td>xzi</td><td>xfag</td><td>xjin</td><td>xpi</td><td>xgu</td><td>xsui</td><td>xxue</td><td>xmo</td><td>xgan</td><td>xfei</td><td>xsen</td><td>xpii</td><td>xdan</td><td>xcag</td></tr><tr><td>肉</td><td>膘</td><td>脂</td><td>肪</td><td>筋</td><td>皮</td><td>骨</td><td>髓</td><td>血</td><td>膜</td><td>肝</td><td>肺</td><td>肾</td><td>脾</td><td>胆</td><td>肠</td></tr><tr><td>xwei</td><td>xnao</td><td>xdu</td><td>xlei</td><td>xjii</td><td>xpag</td><td>xzou</td><td>xzua</td><td>xzao</td><td>xqi</td><td>xyi</td><td>xci</td><td>xti</td><td>xjao</td><td>xnin</td><td>xjia</td></tr><tr><td>胃</td><td>脑</td><td>肚</td><td>肋</td><td>脊</td><td>膀</td><td>肘</td><td>爪</td><td>爪</td><td>鳍</td><td>翼</td><td>翅</td><td>蹄</td><td>角</td><td>鳞</td><td>甲</td></tr><tr><td>xke</td><td>xhui</td><td>xwei</td><td>xyvv</td><td>xdan</td><td>xlum</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>壳</td><td>喙</td><td>尾</td><td>羽</td><td>蛋</td><td>卵</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr></table>

<!-- Page 14 -->

<table><tr><td colspan="3">T:建筑</td></tr></table>

<!-- Page 15 -->

<table><tr><td></td><td>mhou</td><td>mfei</td><td>mbin</td><td>mji</td><td>mqi</td><td>mqie</td><td>mpo</td><td>mxi</td><td>mjie</td><td>mmei</td><td>mgu</td><td>msao</td><td>mnai</td></tr><tr><td></td><td>后</td><td>妃</td><td>嫔</td><td>姬</td><td>妻</td><td>妾</td><td>婆</td><td>媳</td><td>姐</td><td>妹</td><td>姑</td><td>嫂</td><td>奶</td></tr><tr><td></td><td>mma</td><td>msen</td><td>myi</td><td>mlij</td><td>m&amp;e</td><td>mfu</td><td>mnv</td><td>mbi</td><td>mjii</td><td>mni</td><td>mnid</td><td>mjib</td><td>myum</td></tr><tr><td></td><td>妈</td><td>婶</td><td>姨</td><td>娘</td><td>娥</td><td>妇</td><td>女</td><td>婢</td><td>妓</td><td>妮</td><td>妞</td><td>娇</td><td>媛</td></tr><tr><td>婚姻</td><td>mhun</td><td>myin</td><td>mjia</td><td>mqv</td><td>mmei</td><td>mpig</td><td>mpin</td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td></td><td>婚</td><td>姻</td><td>嫁</td><td>娶</td><td>媒</td><td>娉</td><td>姘</td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td colspan="14">N:非金属</td></tr><tr><td></td><td>ndim</td><td>nxi</td><td>nlio</td><td>nlin</td><td>ntan</td><td>ngui</td><td>ndi</td><td>npeg</td><td>nsen</td><td>n&amp;ai</td><td></td><td></td><td></td></tr><tr><td></td><td>碘</td><td>硒</td><td>硫</td><td>磷</td><td>碳</td><td>硅</td><td>碲</td><td>硼</td><td>砷</td><td>砹</td><td></td><td></td><td></td></tr><tr><td colspan="14">石头</td></tr><tr><td></td><td>nkuj</td><td>nyan</td><td>nyv</td><td>njig</td><td>nfan</td><td>nli</td><td>npo</td><td>nsa</td><td>njim</td><td>ncii</td><td></td><td></td><td></td></tr><tr><td></td><td>矿</td><td>岩</td><td>玉</td><td>晶</td><td>矾</td><td>璃</td><td>珀</td><td>砂</td><td>碱</td><td>磁</td><td></td><td></td><td></td></tr><tr><td colspan="14">石器</td></tr><tr><td></td><td>nwa</td><td>nci</td><td>npig</td><td>nweg</td><td>ngum</td><td>nzum</td><td>nmo</td><td>ntao</td><td>nbi</td><td>ndie</td><td>nhu</td><td>ngag</td><td></td></tr><tr><td></td><td>瓦</td><td>瓷</td><td>瓶</td><td>瓮</td><td>罐</td><td>砖</td><td>磨</td><td>陶</td><td>璧</td><td>碟</td><td>壶</td><td>缸</td><td></td></tr><tr><td></td><td>nmin</td><td>npan</td><td>ntan</td><td>nwan</td><td>npen</td><td>nzog</td><td>nbei</td><td>npai</td><td>nzan</td><td>nbui</td><td>nyiu</td><td>nsi</td><td></td></tr><tr><td></td><td>皿</td><td>盘</td><td>坛</td><td>碗</td><td>盆</td><td>盅</td><td>碑</td><td>牌</td><td>盏</td><td>杯</td><td>盂</td><td>室</td><td></td></tr><tr><td colspan="14">F:面料织</td></tr><tr><td></td><td>fsi</td><td>fmim</td><td>fnun</td><td>fzi</td><td>fzii</td><td>fsa</td><td>fcou</td><td>fjvm</td><td>frog</td><td>fbu</td><td>fni</td><td>fma</td><td></td></tr><tr><td></td><td>丝</td><td>绵</td><td>纶</td><td>纸</td><td>织</td><td>纱</td><td>绸</td><td>绢</td><td>绒</td><td>布</td><td>尼</td><td>麻</td><td></td></tr><tr><td></td><td>fpi</td><td>fge</td><td>fmao</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td></td><td>皮</td><td>革</td><td>毛</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td colspan="14">衣物布制</td></tr><tr><td></td><td>fyi</td><td>ffu</td><td>fzuj</td><td>fsan</td><td>fpao</td><td>fgua</td><td>fqun</td><td>fku</td><td>fwa</td><td>fxie</td><td>fjin</td><td>fmao</td><td></td></tr><tr><td></td><td>衣</td><td>服</td><td>装</td><td>衫</td><td>袍</td><td>褂</td><td>裙</td><td>裤</td><td>袜</td><td>鞋</td><td>巾</td><td>帽</td><td></td></tr><tr><td></td><td>ffan</td><td>fzag</td><td>fwei</td><td>fpa</td><td>flim</td><td>fmu</td><td>fqi</td><td>ftan</td><td>fbao</td><td>fdou</td><td>ftao</td><td>fdan</td><td></td></tr><tr><td></td><td>帆</td><td>帐</td><td>帷</td><td>帕</td><td>帘</td><td>幕</td><td>旗</td><td>毯</td><td>包</td><td>兜</td><td>套</td><td>单</td><td></td></tr><tr><td colspan="14">H:过程</td></tr><tr><td></td><td>hyv</td><td>hguo</td><td>hda</td><td>hmai</td><td>hqim</td><td>hqi</td><td>hxun</td><td>hjin</td><td>hwei</td><td>hhum</td><td>hfan</td><td>hdie</td><td></td></tr><tr><td></td><td>迂</td><td>过</td><td>达</td><td>迈</td><td>迁</td><td>迄</td><td>巡</td><td>进</td><td>违</td><td>还</td><td>返</td><td>迭</td><td></td></tr><tr><td></td><td>hsi</td><td>htao</td><td>hji</td><td>hsog</td><td>hmi</td><td>hni</td><td>htui</td><td>hbu</td><td>hzao</td><td>hdou</td><td>htou</td><td>hfen</td><td></td></tr><tr><td></td><td>适</td><td>逃</td><td>迹</td><td>送</td><td>迷</td><td>逆</td><td>退</td><td>逋</td><td>造</td><td>逗</td><td>透</td><td>逢</td><td></td></tr><tr><td></td><td>htog</td><td>hyi</td><td>hbi</td><td>h&amp;ao</td><td>hdi</td><td>hdai</td><td>hdun</td><td>hchi</td><td>hyou</td><td></td><td></td><td></td><td></td></tr><tr><td></td><td>通</td><td>遗</td><td>避</td><td>邀</td><td>递</td><td>逮</td><td>遁</td><td>迟</td><td>游</td><td></td><td></td><td></td><td></td></tr><tr><td colspan="14">祭祀</td></tr><tr><td></td><td>hli</td><td>hsii</td><td>hqi</td><td>hzu</td><td>hcan</td><td>hxig</td><td>hdao</td><td>hhuo</td><td>hfu</td><td>hlu</td><td>hzu</td><td>hsen</td><td></td></tr><tr><td></td><td>礼</td><td>祀</td><td>祈</td><td>祝</td><td>禅</td><td>祥</td><td>祷</td><td>祸</td><td>福</td><td>禄</td><td>祖</td><td>神</td><td></td></tr><tr><td colspan="14">Q:颜色</td></tr><tr><td></td><td>qbai</td><td>qci</td><td>qceg</td><td>qhug</td><td>qlv</td><td>qqig</td><td>qlan</td><td>qzi</td><td>qhei</td><td>qhe</td><td>qhui</td><td>qjin</td><td>qyin</td></tr><tr><td></td><td>白</td><td>赤</td><td>橙</td><td>黄</td><td>绿</td><td>青</td><td>蓝</td><td>紫</td><td>黑</td><td>褐</td><td>灰</td><td>金</td><td>银</td></tr><tr><td colspan="14">视效</td></tr><tr><td></td><td>qhuv</td><td>qyao</td><td>qhuj</td><td>q&amp;an</td><td>qhun</td><td>qxim</td><td>qyig</td><td>qxi</td><td>qmig</td><td>qyin</td><td>qtou</td><td></td><td></td></tr><tr><td></td><td>辉</td><td>耀</td><td>晃</td><td>暗</td><td>昏</td><td>显</td><td>映</td><td>晰</td><td>明</td><td>隐</td><td>透</td><td></td><td></td></tr><tr><td colspan="14">时间</td></tr><tr><td></td><td>qzao</td><td>qxi</td><td>qye</td><td>qwan</td><td>qsi</td><td>qcen</td><td>qcun</td><td>qsu</td><td>qxia</td><td>qqou</td><td>qdog</td><td>qji</td><td>qje</td></tr><tr><td></td><td>朝</td><td>昔</td><td>夜</td><td>晚</td><td>时</td><td>晨</td><td>春</td><td>暑</td><td>夏</td><td>秋</td><td>冬</td><td>季</td><td>节</td></tr></table>

<!-- Page 16 -->

<table><tr><td colspan="3">S:液体</td></tr></table>

<!-- Page 17 -->

<table><tr><td colspan="2">J:气元素</td></tr></table>

<!-- Page 18 -->

分类拟音借词:Laloxv语中专门用来从各种语言中借词的借词工具

    结构:由多个不发音的分类字符加一个或多个拟音音节组成

    例如:dp(dapφ:陆战武器)+ tank(英语'tank'的拟音)= dptank(坦克)

        sn(sanφ:水容器    )+ tank(英语'tank'的拟音)= sntank(水柜)

    注意!分类拟音借字的缩写也可以用作分类

    例如:xm(xma:拟音借字'马')+ bo(汉语'驳'的拟音  )= xmbo(驳马:杂色马)

拟音借词造词:分类拟音借词不能用来造词

    因为:分类拟音借词的分类是多音节涵盖的

        如果用来造词的话容易导致分类混乱

本地转义借词:分类拟音借词不仅可以用来从其他语言中借词

        也可以用来从 Laloxv本地词中借词并转变其意思

    例如:sp(sapφ:水战武器)+ taφv(天源)= sptaφv(航母)

        sp(sapφ:水战武器)+ daφv(地源)= spdaφv(登陆舰)

    注意!在口语时如果发生可能混淆的情况时可以拆读

    例如:sptaφv(航母)可以拆读为 "sapφ taφv"

## 常用分类表：

tx(taxo:鸟类) 例如:txkoqve(孔雀;中)

sx(saxo:鱼类) 例如:sxlija(鲨鱼;西)

dx(daxo:兽类) 例如:dxdie(鹿;英)

fx(faxo:飞虫) 例如:fxbutɕfi(蝴蝶;英)

nx(naxo:爬虫) 例如:nxmante(螳螂;法)

qx(qaxo:爬行) 例如:qxja(蟒;日)

sdx(sadoxo:两栖) 例如:sdxrana(蛙;西)

bx(baxo:神兽) 例如:bxqilin(麒麟;中)

zx(zaxo:鬼魂) 例如:zx&oni(鬼;日)

rr(raru:叶子) 例如:rrtabaco(烟叶;西)

rr(riro:草类) 例如:rrkuci(杂草;日)

rw(rawu:花类) 例如:rwrouɕ(玫瑰;法)

rs(rasu:果类) 例如:rsbanana(香蕉;英)

rd(radu:根类) 例如:rdpatata(土豆;西)

tl(talɕ:飞机) 例如:tlkeji(客机;中)

dl(dalɕ:车类) 例如:dlbas(客车;法)

sl(salɕ:船类) 例如:slwalie(帆船;法)

gl(galɕ:乐器) 例如:glgita(吉他;英)

tp(tapɕ:空战武器) 例如:tpfaite(战斗机;英)

dp(dapɕ:陆战武器) 例如:dptank(坦克;英)

sp(sapɕ:水战武器) 例如:spxip(航母;英)

hp(hipɕ:手持武器) 例如:hpgan(枪;英)

sn(sanɕ:水容器) 例如:snbatl(瓶;英)

cn(canɕ:火容器) 例如:cnfenis(暖炉;英)

nk(nakv:石头) 例如:nksiton(石头;英)

ɕk(ɕunakv:矿石) 例如:ɕkmain(矿;英)

qk(qakv:宝石) 例如:qkkerist(水晶;英)

tf(tifɕ:帽子) 例如:tfkɕsk(头盔;法)

lf(lifɕ:上衣) 例如:lfkadigen(毛衣;英)

vf(vifɕ:裤子) 例如:vfsot(短裤;英)

df(difɕ:鞋子) 例如:dfxu(鞋子;英)

ts(taso:雨) 例如:ts&ami(雨;日)

tj(tajo:云) 例如:tjkelaod(云;英)

tsk(tasokv:雪) 例如:tsksino(雪;英)

txfeni(凤凰;法) txcobo(乌鸦;英)

sxxak(鲨鱼;英) sxfix(鱼;英)

dxtige(老虎;英) dxfoks(狐狸;英)

fxgep(蜂;法) fxhaci(蜂;日)

nxhomiga(蚂蚁;西) nxqv(蛆;中)

qxhehi(蛇;日) qxtoti(龟;法)

sdxfag(蛙;英) sdxtiton(蝾螈;英)

bxxvwu(玄武;中) bxdagon(龙;英)

zxdimen(魔鬼;英) zxgost(幽灵;英)

rrlif(树叶;英)

rrras(牧草;英)

rwkiquka(菊花;日) rwnasis(水仙;法)

rs&apl(苹果;英) rscoco(椰子;西)

rdpatat(番薯;法)

tlyvsuji(运输机;中)

dltaksi(出租车;英) dlmoto(摩托;中)

slcelu(独木舟;英) slbagi(驳船;英)

gltambu(鼓;法) glfue(笛子;日)

tp&etak(攻击机;英)

dpbinde(装甲车;法)

spcuise(巡洋舰;英)

hptaqi(太刀;日) hpheqit(战斧;英)

snkame(罐子;日) sntank(水箱;英)

cnro(炉;日) cnximine(壁炉;法)

nkmab(大理石;法) nkgeranit(花岗石;法)

qk&ab(琥珀;法)

tfboina(贝蕾帽;西)

lftixφt(T恤;英)

vfpants(裤子;英)

dfbot(长靴;法)

tsrein(雨;英)

tjkelaje(彩云;西)

tskyuki(雪;日)

xm(xma:马)    例如:xmdi(馰)    xmzu(駢)    xmpi(駓)    xmli(骊)    xmqi(骐)    xmyu(驕)

xy(xyv:鱼)    例如:xyji(鲫)    xyli(鲤)    xygui(鲑)    xyxun(鲟)    xysa(鲨)

xc(xcog:虫)    例如:xczu(蛛)    xcyi(蚁)    xcxe(蝎)    xcqv(蛆)

xs(xse:蛇)    例如:xsmag(蟒)    xsjya(蛟)

rg(rgo:果)    例如:rgbanana(香蕉)    rggalana(瓜拉那果)

rh(rhua:花)    例如:rhmudan(牡丹)    rhmeigui(玫瑰)

rg(rgen:根)    例如:rgbalagen(板蓝根)    rggegen(葛根)

<!-- Page 19 -->

## 第 6 节 分类专有名词

*ID> Laloxv@aliyun.com

分类专有名词：Laloxv 语中专用于借专有名词的分类拟音借词分支

分类专有名词:Laloxv语中专用于借专有名词的分类拟音借词分支
结构:由一个不发音的专有名分类字符加大写字符开头的一个或多个拟音音节组成
例如:l(lvfa:国名)+ Zonggo(汉语'中国'的拟音   )= lZonggo(中国)
    x(xvfa:区名)+ Alaska(英语'alaska'的拟音)= xAlaska(阿拉斯加)
本地转义借词:分类专有名词也可以用来将一个本地普通词转义成一个专有名词
例如:l(lvfa:国名)+ xuxv(中心)= lXuxv(中心之国中国)
    l(lvfa:国名)+ qayo(太阳)= lQayo(太阳之国日本)
注意!在口语时如果发生可能混淆的情况时可以拆读
例如:lXuxv(中国)可以拆读为 "lvfa xuxv"

专有名分类表：

1(lvfa:国家名)例如：1Kuba(古巴) 1Rexie(俄罗斯) 1Boφi(巴西)

x(xvfa:区域名) 例如：xToki(东京) xBejig(北京) xPari(巴黎)

t(tvfa:组织名) 例如：tQina Daili(中国新闻)

d(dɕfa:道路名) 例如：dYouyi(友谊路)

w(wɕfa:图画名) 例如：wQing ming sang he tu(清明上河图)

b(bφfa:图书名) 例如：bSanzijig(三字经)

y(yafa:星星名) 例如： yBeidou(北斗)

s(safa:水域名) 例如：sCangjiy(长江) sHuanghe(黄河) sDonghai(东海)

q(qafa:电影名) 例如：qKingkog(金刚)

g(gafa:歌曲名) 例如：gHope(希望)

φ(φafa:时间名) 例如：φQingmig(清明节) φNiv(年) φDuanwu(端午)

v(vafa:人物名) 例如：vKingkog(金刚) vTangmu(汤姆) vJeri(杰瑞)

<!-- Page 20 -->

## 第 7 节 关联拟音借动字

关联拟音借动字:Laloxv语中用来从汉字中借动作字的借字工具

结构:由一个动作相关的意音音节和一个拟音音节组成

例如:honr(手拿)= hohe(我手)+ na(汉字'拿'的拟音) ->替换 a 为 r= honr(手拿)

    hitl(手提)= hihu(他手)+ ti(汉字'提'的拟音) ->替换 i 为 l= hitl(手提)

    detl(脚踢)= dedi(你脚)+ ti(汉字'踢'的拟音) ->替换 i 为 l= detl(脚踢)

    liwc(身卧)= lilu(他身)+ wo(汉字'卧'的拟音) ->替换 o 为 c= liwc(身卧)

注意!为了与纯意音的同音词作区分

    借动字的拟音音节必须要替换元音为伪装元音

例如:cosc(口说)= coce(我口)+ so(汉字'说'的拟音)= coso(口说)

    为了与纯意音的同音词 coso(口水:coce+ saso)区分

    借动字中的拟音音节中的元音 o 必须替换为伪装元音 c[读 o]写成 cosc(口说)

注意!由于在借动字的每个意音关联下都有大量的单个元音拟音闲置//5x22=110 个

    所以在从汉字中借动字时尽量将汉字拟音的元音简化为单元音

例如:xixu(他心)+ xa(汉字'想'(xiang)的简化拟音)= xixr(心想)

    qoq(我眼)+ ka(汉字'看'(kan) 的简化拟音)= qocr(眼看)

注意!关联拟音借动字的词性仍然是名词 如果要作动词使用需加上动词头缀

例如:a(要)+ legl(身跪)= alegl(去跪下)

    i(着)+ xoxr(心想)= ixoxr(心想着)

注意!关联拟音借动字可以直接用于造词

例如:ligl(身跪)+ vavo(人)= liglvo(跪者)

    sact(水沉)+ salφ(船)= sactsalφ(沉船)

注意!关联拟音借动字不一定非得用来借汉字

    也可以用一个借动字来表示全新的情况

例如:haho(电)+ qa(非汉字拟音)= haqr(电穿)用于表示电击穿绝缘体的过程

伪装元音替换表:

a 替换为 r    eo 替换为 θ    ai 替换为 5

o 替换为 c    ia 替换为 1    iu 替换为 6

e 替换为 t    ao 替换为 2    ui 替换为 7

i 替换为 l    ei 替换为 3    ou 替换为 8

u 替换为 h    ie 替换为 4    ua 替换为 9

v 替换为 k

## 关联拟音借动字表：

lo~,le~,li~(和身体关联的借动字)

<table><tr><td>lotr</td><td>loll</td><td>lowc</td><td>lopr</td><td>lobr</td><td>logl</td><td>loc</td><td>lokc</td><td>loyl</td><td>lozc</td><td>loyc</td><td>lofh</td><td>lotl</td><td>loyk</td></tr><tr><td>身躺</td><td>身立</td><td>身卧</td><td>身趴</td><td>身拜</td><td>身跪</td><td>身缩</td><td>身靠</td><td>身依</td><td>身坐</td><td>身仰</td><td>身俯</td><td>身替</td><td>身殒</td></tr></table>

xo~,xe~,xi~(和心灵关联的借动字)

<table><tr><td>xokc</td><td>xokl</td><td>xoxl</td><td>xoht</td><td>xoyc</td><td>xopr</td><td>xoyh</td><td>xonl</td><td>xoxr</td><td>xosr</td><td>xoll</td><td>xonh</td><td>xohk</td><td>xohl</td></tr><tr><td>心恐</td><td>心惊</td><td>心喜</td><td>心恨</td><td>心忧</td><td>心怕</td><td>心愿</td><td>心念</td><td>心想</td><td>心伤</td><td>心恋</td><td>心怒</td><td>心悔</td><td>心恢</td></tr><tr><td>xo&amp;h</td><td>xotc</td><td>xott</td><td>xojc</td><td>xojk</td><td>xoyl</td><td>xolk</td><td>xobt</td><td>xoml</td><td>xoyk</td><td>xocl</td><td>xohc</td><td>xolt</td><td>xopl</td></tr><tr><td>心爱</td><td>心痛</td><td>心疼</td><td>心焦</td><td>心惧</td><td>心疑</td><td>心虑</td><td>心悲</td><td>心悯</td><td>心欲</td><td>心慈</td><td>心惑</td><td>心愣</td><td>心平</td></tr></table>

to~, te~, ti~(和头部关联的借动字)

<table><tr><td>toyc</td><td>tofh</td><td>toch</td><td>tokc</td><td>tozc</td><td>toyr</td><td>tobr</td><td>todc</td><td>tohc</td></tr><tr><td>头仰</td><td>头俯</td><td>头垂</td><td>头叩</td><td>头转</td><td>头摇</td><td>头摆</td><td>头点</td><td>头晃</td></tr></table>

do~,de~,di~(和脚部关联的借动字)

<table><tr><td>dodt</td><td>docr</td><td>dotr</td><td>dotl</td><td>dotc</td><td>dokc</td><td>domt</td><td>dobc</td><td>dodc</td><td>dopc</td><td>dozr</td><td>dodr</td><td>dodh</td><td>dogl</td></tr><tr><td>脚蹬</td><td>脚踩</td><td>脚踏</td><td>脚踢</td><td>脚跳</td><td>脚跨</td><td>脚迈</td><td>脚蹦</td><td>脚蹈</td><td>脚跑</td><td>脚站</td><td>脚踮</td><td>脚蹲</td><td>脚跪</td></tr></table>

wo~,we~,wi~(和面部关联的借动字)

<table><tr><td>woxc</td><td>wokh</td><td>wobt</td><td>woyc</td><td>wonh</td><td>wokc</td><td>wokl</td><td>wojk</td></tr><tr><td>面笑</td><td>面哭</td><td>面悲</td><td>面忧</td><td>面怒</td><td>面恐</td><td>面惊</td><td>面惧</td></tr></table>

<!-- Page 21 -->

## 第 8 节 关联拟音借动字

bo~,be~,bi~(和背部关联的借动字)

bokc bobl

背靠 背背

## ho~,he~,hi~(和手部关联的借动字)

<table><tr><td>honr</td><td>holr</td><td>hotl</td><td>hoth</td><td>hotc</td><td>hotr</td><td>hobc</td><td>hoyc</td><td>howr</td><td>hopt</td><td>hodr</td><td>homc</td><td>hosl</td><td>hoct</td></tr><tr><td>手拿</td><td>手拉</td><td>手提</td><td>手推</td><td>手掏</td><td>手抬</td><td>手抱</td><td>手拥</td><td>手挽</td><td>手拍</td><td>手打</td><td>手摸</td><td>手撕</td><td>手扯</td></tr><tr><td>howc</td><td>hoch</td><td>ho&amp;m</td><td>hoz</td><td>hofh</td><td>hohh</td><td>holh</td><td>hojt</td><td>hoqc</td><td>hocc</td><td>hosr</td><td>hoz</td><td>hoz</td><td>hoct</td></tr><tr><td>手握</td><td>手捶</td><td>手按</td><td>手捉</td><td>手扶</td><td>手护</td><td>手撸</td><td>手接</td><td>手揉</td><td>手搓</td><td>手撒</td><td>手找</td><td>手招</td><td>手撒</td></tr></table>

## yo~,ye~,yi~(和手指关联的借动字)

yoz1  yokc  yoza  yocc  yoqr  yojh

指指  指扣  指抓  指戳  指掐  指揪

## co~,ce~,ci~(和嘴部关联的借动字)

<table><tr><td>coth</td><td>coc1</td><td>coch</td><td>cocr</td><td>cojc</td><td>coht</td><td>cohr</td><td>cott</td><td>codc</td><td>coyc</td><td>cosl</td><td>coyl</td><td>coht</td><td>coyr</td></tr><tr><td>口吐</td><td>口吃</td><td>口吹</td><td>口唱</td><td>口叫</td><td>口喊</td><td>口含</td><td>口吞</td><td>口叼</td><td>口咬</td><td>口食</td><td>口饮</td><td>口喝</td><td>口咽</td></tr></table>

COSC

口说

## go~, ge~, gi~(和耳朵关联的借动字)

## got1  gowt  gol1

9011 90wt 9011

耳听 耳闻 耳聆

so~,se~,si~(和舌头关联的借动字)

sotl  socr  sosl

舌舔   舌尝   舌舐

ko~,ke~,ki~(和牙齿关联的借动字)

koyr kokt kojc

牙咬 牙啃 牙嚼

zo~,ze~,zi~(和眼皮关联的借动字)

zozt    zobl    zozr

脸睁    脸闭    脸眨

## qo~,qe~,qi~(和眼睛关联的借动字)

<table><tr><td>qokr</td><td>qogr</td><td>qoqk</td><td>qodl</td><td>qopl</td><td>qosl</td><td>qojl</td><td>qowr</td><td>qotl</td><td>qodt</td><td>qoml</td><td>qodh</td><td>qost</td><td>qosr</td></tr><tr><td>眼看</td><td>眼观</td><td>眼觑</td><td>眼盯</td><td>眼瞟</td><td>眼视</td><td>眼见</td><td>眼望</td><td>眼眺</td><td>眼瞪</td><td>眼瞄</td><td>眼睹</td><td>眼省</td><td>眼赏</td></tr></table>

## jo~,je~,ji~(和鼻子关联的借动字)

joxc   jowt   johk   joxl   joqr   joht

鼻嗅   鼻闻   鼻呼   鼻吸   鼻呛   鼻哼

## ta~(和天关联的借动字)

tajr taml ta&m taht talc

天降 天明 天暗 天黑 天亮

## ca~(和火关联的借动字)

carr casc calc caft cabc caxl camt

火燃 火烧 火燎 火焚 火爆 火熄 火灭

## sa~(和水关联的借动字)

<table><tr><td>satr</td><td>salh</td><td>samr</td><td>sayl</td><td>sajl</td><td>sapc</td><td>sast</td><td>sact</td><td>safh</td><td>sapl</td><td>sate</td><td>saxl</td><td>sacc</td><td>sadl</td></tr><tr><td>水淌</td><td>水流</td><td>水漫</td><td>水溢</td><td>水浸</td><td>水泡</td><td>水渗</td><td>水沉</td><td>水浮</td><td>水漂</td><td>水淘</td><td>水洗</td><td>水冲</td><td>水涤</td></tr></table>

## xa~(和命关联的借动字)

xast xazr xash xawl xasl

命生 命长 命衰 命危 命死

<!-- Page 22 -->

## 第 8 节 分阶段名词

<table><tr><td colspan="10">分阶段名词:用来表示事物由开始到结束的每个不同阶段的名词结构:由代表该事物的名词加代表不同阶段的程度元音组成例如:φaφo(时间)+ ua(程度元音:终)= φaua(时间最终) vavo(人)+ ia(程度元音:始)= vaia(初生婴儿)</td></tr><tr><td colspan="10">常用分阶段名词表:</td></tr><tr><td colspan="10">φaφo(时间)阶段表:</td></tr><tr><td>φaeo 预备</td><td>φaia 最初</td><td>φaao 初期</td><td>φaei 早期</td><td>φaie 前期</td><td>φaai 中期</td><td>φaiu 后期</td><td>φaui 晚期</td><td>φaou 末期</td><td>φaua 最终</td></tr><tr><td colspan="10">taφo(天时)阶段表:</td></tr><tr><td>taeo ----</td><td>taia 黎明</td><td>taao 清晨</td><td>taei 早晨</td><td>taie 午前</td><td>taai 中午</td><td>taiu 午后</td><td>taui 傍晚</td><td>taou 夜晚</td><td>taua 深夜</td></tr><tr><td colspan="10">daφo(地时)阶段表:</td></tr><tr><td>daeo ----</td><td>daia 初春</td><td>daao 春天</td><td>daei 晚春</td><td>daie 初夏</td><td>daai 夏天</td><td>daiu 初秋</td><td>daui 秋天</td><td>daou 冬天</td><td>daua 深冬</td></tr><tr><td colspan="10">vavo(人)阶段表:</td></tr><tr><td>vaeo 胎儿</td><td>vaia 婴儿</td><td>vaao 幼儿</td><td>vaei 儿童</td><td>vaie 少年</td><td>vaai 青年</td><td>vaiu 中年</td><td>vaui 晚年</td><td>vaou 老年</td><td>vaua ----</td></tr><tr><td colspan="10">pavo(男人)阶段表:</td></tr><tr><td>paeo 男胎</td><td>paia 男婴</td><td>paao 男幼</td><td>paei 男童</td><td>paie 男孩</td><td>paai 男子</td><td>paiu 男人</td><td>paui 大叔</td><td>paou 大爷</td><td>paua ----</td></tr><tr><td colspan="10">mavo(女人)阶段表:</td></tr><tr><td>maeo 女胎</td><td>maia 女婴</td><td>maao 女幼</td><td>maei 女童</td><td>maie 女孩</td><td>maai 女子</td><td>maiu 女人</td><td>maui 大妈</td><td>maou 大娘</td><td>maua ----</td></tr></table>

<!-- Page 23 -->

## 第 9 节 关系间缀

!bug> Laloxv@aliyun.com

关系间缀:在 Laloxv 造词的两个词素之间用于描述这两个词素关系的中间词缀
例如:mahpo(双亲  )= mamo(妈)+ h(和:关系间缀)+ papo(爸)
    matmo(外婆  )= mamo(妈)+ t(上:关系间缀)+ mamo(妈)
    sadlφ(潜艇  )= saso(水)+ d(下:关系间缀)+ lφ(机器)
    yafvo(外星人)= yayo(星)+ f(外:关系间缀)+ vavo(人)
注意!关系间缀'x' 'k' 是同类事物的相互或相对关系
例如:bvkgo(争论)应理解为 bvgo(语言)+ k(对)+ bvgo(语言)
    而不是 bvba(信息)+ k(对)+ gago(声音)
同样:bvxgo(对话)应理解为 bvgo(语言)+ x(互)+ bvgo(语言)
    而不是 bvba(信息)+ x(互)+ gago(声音)
注意!在造词时关系间缀后的分类拟音借字的元音不用替换为伪装元音
例如:sadxlog(潜龙)= saso(水)+ d(下:关系间缀)+ xlog(龙)
对比:sax1cg (水龙) //xlog 中的元音'o'被替换为伪装元音'c'

## 关系间缀表：

<table><tr><td>_l_(里)</td><td>例如:calpjiv(火中剑)</td><td>salxyv(水中鱼)</td><td>hillv(手中物)</td></tr><tr><td>_f_(外)</td><td>例如:tafvo(宇航员)</td><td>yafvo(外星人)</td><td>lvfvo(外国人)</td></tr><tr><td>_t_(上)</td><td>例如:datnakv(地上石)</td><td>satrye(水上叶)</td><td>sattalφ(水上飞机)</td></tr><tr><td>_d_(下)</td><td>例如:dadtceg(地下城)</td><td>dadtφ(地堡)</td><td>dadlφ(盾构机)</td></tr><tr><td>_j_(前)</td><td>例如:vajvo(先驱)</td><td>φajvo(先知)</td><td>vujvv(领先)</td></tr><tr><td>_b_(后)</td><td>例如:vabvo(追随者)</td><td>φabvo(后知后觉者)</td><td>vubvv(落后)</td></tr><tr><td>_p_(右)</td><td>例如:sapdo(右岸)</td><td>dapya(南方)</td><td></td></tr><tr><td>_m_(左)</td><td>例如:samdo(左岸)</td><td>damya(北方)</td><td></td></tr><tr><td>_s_(变)</td><td>例如:kusso(融化)</td><td>saskv(凝固)</td><td>kussv(软化)</td></tr><tr><td>_w_(动)</td><td>例如:sawfφ(洗衣)</td><td>sawlu(洗澡)</td><td>liwso(游泳)</td></tr><tr><td>_φ_(源)</td><td>例如:vaφro(塑料)</td><td>vaφvo(人造人)</td><td>raφvo(木头人)</td></tr><tr><td>_y_(向)</td><td>例如:liyso(跳水)</td><td>taydo(落下)</td><td>qoyto(仰望)</td></tr><tr><td>_h_(和)</td><td>例如:fahso(风水)</td><td>pahmo(父母)</td><td>mahpo(双亲)</td></tr><tr><td>_g_(旁)</td><td>例如:vagvo(旁人)</td><td>pvgvo(辅助者)</td><td>sagdo(岸边)</td></tr><tr><td>_x_(互)</td><td>例如:bvxgo(对话)</td><td>bvxba(交流)</td><td>vuxvv(交换)</td></tr><tr><td>_k_(对)</td><td>例如:bvkgo(争论)</td><td>vakvo(对手)</td><td>vukvv(敌对)</td></tr><tr><td>_q_(样)</td><td>例如:saqko(液态金属)</td><td>quqvo(隐形人)</td><td>quqtapφ(隐形战斗机)</td></tr><tr><td>_z_(似)</td><td>例如:vazlφ(智能机器)</td><td>fazvo(风似的人)</td><td>cazxo(火似的生命)</td></tr><tr><td>_c_(缺)</td><td>例如:vaclφ(无人机器)</td><td>sacno(干土)</td><td>kφcvo(穷人)</td></tr><tr><td>_v_(含)</td><td>例如:vavlφ(有人机器)</td><td>savno(湿土)</td><td>kavnakv(矿石)</td></tr></table>

<!-- Page 24 -->

## 第 10 节 标签尾缀

标签(标签贴词):是指可像标签贴纸一样粘贴在动词或名词上

    用来描述 状态 程度 数量 等附加信息的一类词的统称

例如:aoqy tato(红色的 天空)中的'aoqy'就是一个颜色描述类'_qy'标签

标签的分类:标签可分为 静态标签 和 动态标签 两类

静态标签:是专门粘贴在名词上的标签 以'y'或含'_y'尾缀为标签的识别尾缀

    在 Laloxv 语中的形容词和量词都是静态标签形式的

例如:saogairy xyv(25 条 鱼)中的'saogairy'就是一个数量描述类静态标签

    ouaosy ckaoyv(麻辣 烤鱼)中的'ouaosy'就是一个味道描述类静态标签

动态标签:是专门粘贴在动词上的标签 以'w'或含'_w'尾缀为标签的识别尾缀

    在 Laloxv 语中的副词和动量词都是动态标签形式的

例如: haiw adalφy xGuiyag

    高速 驶向    贵阳

    中的'haiw'就是一个通用类动态标签

静态标签转名词:将静态标签尾缀中的'y'替换为'e'就可以将标签转换为名词

例如:aoqy(形容词:红色的)->替换 y 为 e= aoqe(名词:红颜色)

动态标签转名词:动态标签不能转为名词

注意!如果需要从别的语言中借形容词或副词

例如:可以使用 纯拟音+ 标签尾 的方式

    &hum(纯拟音:英语 humor)+ py(男形标签尾)= &humopy(幽默的)

//更多静态标签例词见"形容词篇"

<table><tr><td>_y (通用描述标签尾缀)</td><td>例如:touy (极高的)= tou (极高)+_y (通用尾)= touy (极高的)</td></tr><tr><td>_ly (身态描述标签尾缀)</td><td>例如:maily (虚弱的)= mai (弱)+_ly (身态尾)= maily (弱身的)</td></tr><tr><td>_xy (心情描述标签尾缀)</td><td>例如:caxy (着急的)= caco (火)+_xy (心情尾)= caxy (火心的)</td></tr><tr><td>_ty (结构描述标签尾缀)</td><td>例如:rutvty (层级的)= rutv (层级)+_ty (组合尾)= rutvty (级构的)</td></tr><tr><td>_dy (质感描述标签尾缀)</td><td>例如:rady (木质的)= raro (木)+_dy (材质尾)= rady (木质的)</td></tr><tr><td>_py (男形描述标签尾缀)</td><td>例如:rapy (迟钝的)= raro (木)+_py (男形尾)= rapy (木男的)</td></tr><tr><td>_my (女形描述标签尾缀)</td><td>例如:qamy (活泼的)= qaqo (光)+_my (女形尾)= qamy (光女的)</td></tr><tr><td>_wy (表情描述标签尾缀)</td><td>例如:sawy (哭泣的)= saso (水)+_wy (表情尾)= sawy (水脸的)</td></tr><tr><td>_by (评价描述标签尾缀)</td><td>例如:taiby (高级的)= tai (高)+_by (评价尾)= taiby (高级的)</td></tr><tr><td>_ny (物主描述标签尾缀)</td><td>例如:lony (我的)= lole (我)+_ny (物主尾)= lony (我的)</td></tr><tr><td>_fy (温度描述标签尾缀)</td><td>例如:qafy (温暖的)= qaqo (光)+_fy (温度尾)= qafy (光温的)</td></tr><tr><td>_hy (关系描述标签尾缀)</td><td>例如:φaihy (陌生的)= φai (新)+_hy (关系尾)= φaihy (新系的)</td></tr><tr><td>_sy (味道描述标签尾缀)</td><td>例如:aosy (辣味的)= ao (红)+_sy (味道尾)= aosy (红味的)</td></tr><tr><td>_ky (价值描述标签尾缀)</td><td>例如:caiky (珍稀的)= cai (少)+_ky (价值尾)= caiky (珍稀的)</td></tr><tr><td>_qy (颜色描述标签尾缀)</td><td>例如:raiqy (缤纷的)= rai (多)+_qy (色彩尾)= raiqy (多彩的)</td></tr><tr><td>_zy (形状描述标签尾缀)</td><td>例如:yazy (星形的)= yayo (星)+_zy (形状尾)= yazy (星形的)</td></tr><tr><td>_gy (声情描述标签尾缀)</td><td>例如:caigy (安静的)= cai (少)+_gy (声情尾)= caigy (少声的)</td></tr><tr><td>_jy (气味描述标签尾缀)</td><td>例如:xyvjy (鱼腥味)= xyv (鱼)+_jy (气味尾)= xyvjy (鱼味的)</td></tr><tr><td>_ry (数量描述标签尾缀)</td><td>例如:tary (天量的)= tato (天)+_ry (数量尾)= tary (天数的)</td></tr><tr><td>_cy (缺陷描述标签尾缀)</td><td>例如:ticy (脑残的)= titu (头)+_cy (缺陷尾)= ticy (头缺的)</td></tr><tr><td>_φy (时间描述标签尾缀)</td><td>例如:caφy (危急的)= caco (火)+_φy (时间尾)= caφy (火时的)</td></tr><tr><td>_vy (身份描述标签尾缀)</td><td>例如:taivy (高贵的)= tai (高)+_vy (身份尾)= taivy (高位的)</td></tr></table>

<!-- Page 25 -->

动态标签尾缀表：

//更多动态标签例词见"副词篇"

 $$ \_{w}(\text{通用描述标签尾缀})例如:\mathsf{faiw}(\text{轻轻})=\mathsf{fai}(\text{轻})+\text{\_w}(\text{通用尾})=\mathsf{faiw}(\text{轻轻地}) $$

 $$ \mathrm{lw(范围描述标签尾缀)~例如:svlw(始终)=svsa(过程)+lw(范围尾)=svlw(过程范围)} $$

 $$ \mathrm{xw}(\text{态度描述标签尾缀})~\text{例如}:\mathrm{qvxw}(\text{索性})=\mathrm{qvqa}(\text{开放})+\mathrm{xw}(\text{态度尾})=\mathrm{qvxw}(\text{态度开放}) $$

 $$ \mathrm{tw}(\text{判断描述标签尾缀})~\text{例如}:\mathrm{kvtw}(\text{毕竟})=\mathrm{kvka}(\text{恒定})+\mathrm{tw}(\text{判断尾})=\mathrm{kvtw}(\text{判断恒定}) $$

 $$ \mathrm{dw}(\text{程度描述标签尾缀})~\text{例如}:\mathrm{cudw}(\text{难以})=\mathrm{cucv}(\text{空缺})+\mathrm{dw}(\text{程度尾})=\mathrm{cudw}(\text{程度空缺}) $$

 $$ \mathrm{pw(力度描述标签尾缀)} $$

 $$ \mathrm{mw}(\text{幅度描述标签尾缀})~\text{例如}:\mathrm{cumw}(\text{差点})=\mathrm{cucv}(\text{空缺})+\mathrm{mw}(\text{幅度尾})=\mathrm{cumw}(\text{幅度空缺}) $$

 $$ \mathrm{bw}(\text{概率描述标签尾缀})~\text{例如:}~\mathrm{raibw}(\text{经常})=\mathrm{rai}(\text{多})+\mathrm{bw}(\text{概率尾})=\mathrm{raibw}(\text{概率多}) $$

 $$ \mathrm{nw}(\text{任意描述标签尾缀})~\text{例如}:\varphi\mathrm{anw}(\text{随时})=\varphi\alpha\varphi\mathrm{o}(\text{时间})+\mathrm{nw}(\text{任意尾})=\varphi\mathrm{anw}(\text{任意时间}) $$

 $$ \mathrm{fw}(\text{方式描述标签尾缀})~\text{例如:}~\mathrm{rufw}(\text{重新})=\mathrm{rurv}(\text{重复})+\mathrm{fw}(\text{方式尾})=\mathrm{rufw}(\text{重复方式}) $$

 $$ \mathrm{yw}(\text{指示描述标签尾缀})~\text{例如}:\varphi uyw(\text{从此})=\varphi u\varphi v(\text{源头})+\mathrm{yw}(\text{指示尾})=\varphi uyw(\text{源头指示}) $$

 $$ \mathrm{hw(关系描述标签尾缀)~例如:nvhw(相互)=nvna(相同)+hw(关系尾)=nvhw(相同关系)} $$

 $$ \mathrm{sw}(\text{变化描述标签尾缀})~\text{例如:}~\mathrm{hasw}(\text{突然})=\mathrm{haho}(\text{闪})+\mathrm{sw}(\text{变化尾})=\mathrm{hasw}(\text{闪变化}) $$

 $$ \mathrm{kw}(\text{恒定描述标签尾缀})~\text{例如}:\mathrm{xakw}(\text{注定})=\mathrm{xaxo}(\text{生命})+\mathrm{kw}(\text{恒定尾})=\mathrm{xakw}(\text{生命恒定}) $$

 $$ \mathrm{qw}(\text{效果描述标签尾缀})~\text{例如}:\mathrm{quqw}(\text{白白})=\mathrm{quqv}(\text{空透})+\mathrm{qw}(\text{效果尾})=\mathrm{quqw}(\text{空效果}) $$

 $$ \mathrm{zw}(\mathrm{猜测描述标签尾缀})~\mathrm{例如}:\mathrm{gvzw}(\mathrm{大概})=\mathrm{gvga}(\mathrm{模糊})+\mathrm{zw}(\mathrm{猜测尾})=\mathrm{gvzw}(\mathrm{模糊猜测}) $$

 $$ \mathrm{gw}(\text{发声描述标签尾缀})=\mathrm{qugw}(\text{默默})=\mathrm{quqv}(\text{空透})+\mathrm{gw}(\text{发声尾})=\mathrm{qugw}(\text{空声}) $$

 $$ \mathrm{jw}(\text{感觉描述标签尾缀})~\text{例如:}~\mathrm{gvjw}(\text{仿佛})=\mathrm{gvga}(\text{模糊})+\mathrm{jw}(\text{感觉尾})=\mathrm{gvjw}(\text{模糊感觉}) $$

 $$ \mathrm{rw}(\text{频次描述标签尾缀})~\text{例如}:\mathrm{rurw}(\text{屡次})=\mathrm{rurv}(\text{重复})+\mathrm{rw}(\text{频次尾})=\mathrm{rurw}(\text{重复多次}) $$

 $$ \mathrm{cw}(\text{疑问描述标签尾缀})~\text{例如}:\varphi\mathrm{vcw}(\text{因何})=\varphi\mathrm{v}\varphi\mathrm{a}(\text{原因})+\mathrm{cw}(\text{疑问尾})=\varphi\mathrm{vcw}(\text{原因疑问}) $$

 $$ \varphi w(\text{时间描述标签尾缀})~\text{例如:}~j\nu\varphi w(\text{按时})=j\nu ja(\text{精确})+\varphi w(\text{感觉尾})=j\nu\varphi w(\text{精确时间}) $$

 $$ \mathrm{vw}(\text{位置描述标签尾缀})~\text{例如}:\mathrm{huvw}(\text{挨个})=\mathrm{huhv}(\text{连接})+\mathrm{vw}(\text{位置尾})=\mathrm{huvw}(\text{连接位置}) $$

<!-- Page 26 -->

## 第 11 节 动词头缀

Laloxv 动词:Laloxv 语没有专门的动词
    Laloxv 语的所有动词都是由 动词头缀+ 其他词 转换而来
例如:a(意向态:要,去)+ dalφ(名词:车)= adalφ(动词:上车)
    e(发生态:起,始)+ taso(名词:雨)= etaso(动词:下起雨)
    i(持续态:着)+ gwu(拟音借字:舞)= igwu (动词:跳着舞)
信息态:动词头缀还被用来表示动词的信息态
    Laloxv 语不使用传统的时态概念
    因为时态只是立足于此刻而观察到的一种信息状态
    所以 Laloxv 语直接用更易理解的信息态来代替时态
例如:意向态 预测态 发生态 持续态 完成态 回顾态 等
注意!因为回顾态 v_因容易和拟音借词混淆
    所以用 φ_代替 v_读音仍为[ü]
注意!意向态 a_在命令句中表示命令态
例如:vTagmu adalφ wla
    汤姆 上车 啦
注意!如果需要从别的语言中借动词
    可以使用 动词头缀+ 纯拟音 的方式
例如:o(预测态:将)+ &copi(纯拟音:英语 copy)= o&copi(将拷贝

## 简单信息态动词头缀表：

<table><tr><td>a_</td><td>(意向态:计划要发生动作 要)</td><td>例如:a+ yaigo(远声)= ayaigo(要打电话)</td></tr><tr><td>o_</td><td>(预测态:预测将发生动作 将)</td><td>例如:o+ yaigo(远声)= oyaigo(将打电话)</td></tr><tr><td>e_</td><td>(发生态:动作刚开始发生 起)</td><td>例如:e+ yaigo(远声)= eyaigo(打起电话)</td></tr><tr><td>i_</td><td>(持续态:动作正在发生中 着)</td><td>例如:i+ yaigo(远声)= iyaigo(打着电话)</td></tr><tr><td>u_</td><td>(完成态:已经完成了动作 了)</td><td>例如:u+ yaigo(远声)= uyaigo(打了电话)</td></tr><tr><td>φ_</td><td>(回顾态:回顾曾发生动作 曾)</td><td>例如:φ+ yaigo(远声)= φyaigo(曾打电话)</td></tr></table>

## 复合信息态动词头缀表：

<table><tr><td>a&#x27;o(空想预测态:假设可能发生动作)</td><td>例如:a&#x27;ogwu (要是能跳舞)</td></tr><tr><td>a&#x27;e(计划发生态:计划将要开始动作)</td><td>例如:a&#x27;eyai (打算离开)</td></tr><tr><td>a&#x27;i(计划持续态:计划将要做着动作)</td><td>例如:a&#x27;igwu (打算跳着舞)</td></tr><tr><td>a&#x27;u(计划完成态:计划将要完成动作)</td><td>例如:a&#x27;udalφ (打算上了车)</td></tr></table>

<table><tr><td>o&#x27;a(正要意向态:预测正要实施动作)</td><td>例如:o&#x27;ayaigo(正要打电话)</td></tr><tr><td>o&#x27;e(就要发生态:预测动作就要发生)</td><td>例如:o&#x27;etaso(就要下雨了)</td></tr><tr><td>o&#x27;i(仍将持续态:预测动作仍将持续)</td><td>例如:o&#x27;itaso(仍将下着雨)</td></tr><tr><td>o&#x27;u(即将完成态:预测动作即将完成)</td><td>例如:o&#x27;udalφ(就快上车了)</td></tr></table>

<table><tr><td>e&#x27;a(无意发生态:下意识做出的动作)</td><td>例如:e&#x27;afaigo(不禁哼起)</td></tr><tr><td>e&#x27;o(刚刚发生态:动作发生在不久前)</td><td>例如:e&#x27;ogago(刚刚响起)</td></tr><tr><td>e&#x27;i(发生持续态:动作发生并且持续)</td><td>例如:e&#x27;igago(响了起来)</td></tr><tr><td>e&#x27;u(瞬间完成态:动作发生并且完成)</td><td>例如:e&#x27;uqoqe(看了一眼)</td></tr></table>

<table><tr><td>i&#x27;a(直到意向态:持续直到打算行动)</td><td>例如:i&#x27;adalφ (直到要上车)</td></tr><tr><td>i&#x27;o(直到预测态:持续直到接近发生)</td><td>例如:i&#x27;otaso (直到快下雨)</td></tr><tr><td>i&#x27;e(直到发生态:持续直到发生动作)</td><td>例如:i&#x27;etaso (直到下起雨)</td></tr><tr><td>i&#x27;u(直到完成态:持续直到完成动作)</td><td>例如:i&#x27;utaso (直到下了雨)</td></tr></table>

<table><tr><td>u&#x27;a(无意完成态:下意识完成的动作)</td><td>例如:u&#x27;aqoqe (忍不住看了)</td></tr><tr><td>u&#x27;o(刚刚完成态:动作完成在不久前)</td><td>例如:u&#x27;oyaigo(刚打了电话)</td></tr><tr><td>u&#x27;e(接连发生态:接连发生重复动作)</td><td>例如:u&#x27;ehofe ( 摸了摸 )</td></tr><tr><td>u&#x27;i(完成持续态:动作完成结果持续)</td><td>例如:u&#x27;itaso (下起雨来了)</td></tr></table>

<table><tr><td>φ&#x27;a(回顾意向态:回顾曾经打算动作)</td><td>例如:φ&#x27;adalφ(曾打算坐车)</td></tr><tr><td>φ&#x27;o(回顾预测态:回顾曾经做出预测)</td><td>例如:φ&#x27;otaso(曾将下雨)</td></tr><tr><td>φ&#x27;e(回顾发生态:回顾曾经发生动作)</td><td>例如:φ&#x27;etaso(曾下起雨)</td></tr><tr><td>φ&#x27;i(回顾持续态:回顾曾经做着动作)</td><td>例如:φ&#x27;idalφ(曾坐着车)</td></tr><tr><td>φ&#x27;u(回顾完成态:回顾曾经完成动作)</td><td>例如:φ&#x27;utaso(曾下了雨)</td></tr></table>

<!-- Page 27 -->

a'φ(再次意向态:打算重复曾经动作)例如:a'φgwu (要再跳舞)

o'φ(再次预测态:预测重现曾经动作) 例如:o'φtaso ( 又将下雨 )

e'φ(再次发生态:再次发生曾经动作)例如:e'φtaso(又下起雨)

i'φ(再次持续态:再次持续曾经动作)例如:i'φgwu (又跳着舞)

u'φ(再次完成态:重复完成曾经动作) 例如:u'φtaso ( 又下了雨 )

e'ua(无意识瞬间完成态:下意识瞬间完成动作)例如:e'uaqoge (忍不住看了一眼)

u'eo(无意识连续发生态:下意识重复发生动作) 例如:u'eohofe ( 不禁摸了摸 )

<!-- Page 28 -->

动词及他语尾：用来指明动词的位置目标或方向目标的动词语尾

例如:a_(要)+ dalφ(车)+ _w(及他语尾: 在 )= adalφw(要行驶在*哪里*)

i_(正)+ dalφ(车)+ _y(及他语尾: 向 )= idalφy(正行驶向*哪里*)

o_(将)+ tato(天)+ _tw(及他语尾:在上)= otatw (将飞在*什么*上)

o_(曾)+ tato(天)+_ny(及他语尾:向内)= otany (曾飞进*什么*内)

注意！及他语尾可以在加动词头缀的情况下单独作介词使用//详见《介词篇》

例如：a_(要)+ _w(及他语尾：在 )= aw (介词：要在)

 $ a_x(x)^2 $ _w(及他语尾：任 )= aw (介词：安任)

i_ (正)+ _y(及他语尾：向 )= iy (介词：正向)

o_(将)+ _tw(及他语尾:在上)= otw(介词:将在*什么*之上)

φ_(曾)+ _dy(及他语尾:向下)= φdy(介词:曾向*什么*之下)

Laloxv 语全体动词及他语尾表：

_w    在 (在) 例如:i_(正)+ dalφ( 车 )+ _w( 在 )= idalφw(正行驶在*哪里*)

_y    向 (向) 例如:a_(要)+ dalφ( 车 )+ _y( 向 )= adalφy(要行驶向*哪里*)

_tw 在上(上) 例如:i_(正)+ dode(我脚)+ _tw(在上)= idotw(正踏在*什么*之上)

_ty 向上(上) 例如:o_(将)+ tato(天空)+ _ty(向上)= otaty(将飞上*哪里*

dw 在下(下)例如:i_(正)+ dado(大地)+ dw(在下)= idadw(正走在*什么*之下)

_dw 在下(下) 例如:I_(正)+ dado(大地)+ _dw(往下)= Idadw(正走在“什么”之下)

_dy 向下(下) 例如:u_(已)+ dado(大地)+ _dy(向下)= udady(已走下*哪里*)

_yw 在前(前) 例如:o_(将)+ vuvv(位置)+ _yw(在前)= ovuyw(将停在*什么*之前)

_wy 向前(过) 例如:i_(正)+ quqv(通透)+ _wy(向前)= iquwy(正通过*什么*向前)

_bw 在后(后) 例如:a_(要)+ φαφο(时间)+ _bw(在后)= αφabw(要等待*什么*之后)

_by 向后(回) 例如:i_(正)+ bibu(他背)+ _by(向后)= ibiby(正退回*哪里*)

_nw 在内(内) 例如:a_(要)+ nφ (容器)+ _nw(在内)= anφnw(要装在*什么*之内)

_ny 向内(进) 例如:i_(正)+ tato(天空)+ _ny(向内)= itany(正飞进*什么*之内)

_fw 在外(外) 例如:φ_(曾)+ rurv(重复)+ _fw(在外)= φrufw(曾徘徊*什么*之外)

_fy 向外(出) 例如:o_(将)+ dalφ( 车 )+ _fy(向外)= odalφfy(将行驶出*哪里*)

_xw 在心(中) 例如:i_(正)+ saso( 水 )+ _xw(在中)= isaxw(正游在*什么*之中)

_xy 向心(紧) 例如:a_(要)+ hehi(他手)+ _xy(向中)= ahexy(去握紧*什么*)

_lw 在周(周) 例如:i_(正)+ xuxv(中心)+ _lw(在周)= ixulw(正围绕*什么*)

_ly 向周(开) 例如:o_(将)+ yai( 远 )+ _ly(向周)= oyaily(将远离*哪里*)

_jw 在中(间) 例如:o_(将)+ rurv(重复)+ _jw(之间)= orujw(将徘徊在*谁*之间)

_jy 向中(迎) 例如:a_(要)+ tato(天空)+ _jy(向中)= atajy(要迎着*什么*飞翔)

_gw 在旁(旁) 例如:i_(正)+ vuvv(位置)+ _gw(在旁)= ivugw(正停留在*什么*旁)

_gy 向旁(让) 例如:o_(将)+ tato(天空)+ _gy(向旁)= otagy(将避开*什么*飞翔)

_hw 在接(挨) 例如:i_(正)+ kukv(固体)+ _hw(在接)= ikuhw(正粘贴在*什么*上)

_hy 向接(近) 例如:a_(要)+ tato(天空)+ _hy(向近)= atahy(要飞近向*哪里*)

<!-- Page 29 -->

动词涉他语尾用来指明动词的源目标或目的目标的动词语尾

动词涉他语尾用来指明动词的源目标或目的目标的动词语尾
例如: $ a_(\text{要})+ $ dalφ(车)+ _vw(涉他语尾:从)= adalφvw(要乘车从*哪里*)
    o_(将)+ dalφ(车)+ _vy(涉他语尾:到)= odalφvy(将行驶到*哪里*)
    i_(正)+ tato(天)+ _qw(涉他语尾:凭)= itaqw(正飞翔凭借*什么*)
    φ_(曾)+ tato(天)+ _qy(涉他语尾:任)= φtaqy(曾飞翔任凭*什么*)
注意!涉他语尾可以在加动词头缀的情况下单独作介词使用//详见《介词篇》
例如: $ a_(\text{要})+ $ _vw(涉他语尾:从)= avw(介词:要从)
    φ_(曾)+ _py(涉他语尾:把)= φpy(介词:曾把)
    i_(正)+ _pw(涉他语尾:被)= ipw(介词:正被)
    o_(将)+ _my(涉他语尾:使)= omy(介词:将使)

Laloxv 语全体动词涉他语尾表：

 $$ \begin{aligned}&\mathrm{_pw~由力量(被)~例如:a(要)+tato(天空)+_pw(被)=atapw(要飞翔被*什么*)}\\&\mathrm{_py~至力量(把)~例如:o(将)+tato(天空)+_py(把)=otapy(将放飞把*什么*)}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{mw~由感觉(对)~例如:i(正)+~yai(远)+~mw(对)=~iyaimw(正疏远对*什么*)}\\&\mathrm{my~至感觉(使)~例如:o(将)+~yai(远)+~my(使)=~oyaimy(将疏远使*什么*)}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{\_sw~由过程(经)~例如:a(要)+wuwv(相符)+\_sw(经)=awusw(要经*什么*同意)}\\&\mathrm{\_sy~至过程(让)~例如:o(将)+tato(天空)+\_sy(让)=otasy(将让*什么*飞翔)}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{\_{k}w~由标准(据)~例如:i(正)+svsa(变化)+\_kw(据)=~isvkw(跟据*什么*变化)}\\&\mathrm{\_{k}y~至标准(按)~例如:a(要)+vuvv(位置)+\_ky(按)=~avuky(要按*什么*排列)}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{\_qw~由开放(凭)~例如:a(要)+tato(天空)+\_qw(凭)=ataqw(要飞翔凭*什么*)}\\&\mathrm{\_qy~至开放(任)~例如:\varphi(曾)+tato(天空)+\_qy(任)={\varphi}taqy(曾任*什么*飞翔)}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{zw~由限制(于)~例如:o(将)+tato(天空)+zw(于)=otazw(将飞翔于*哪里*)//范围限定}\\&\mathrm{zy~至限制(以)~例如:a(要)+tato(天空)+zy(以)=atazy(要飞翔以*什么*)//目标限定}\end{aligned} $$

 $$ \begin{aligned}&\_{r}w~\text{由数量(由)}~\text{例如:}o(\text{将})+\mathrm{tvta}(\text{组织})+\_{rw}(\text{由})=~\mathrm{otvrw}(\text{将构成由*多少*})\\&\_{ry}~\text{至数量(至)}~\text{例如:}a(\text{要})+\mathrm{tato}(\text{天空})+\_{ry}(\text{至})=~\mathrm{atary}(\text{要飞翔至*多少*})\end{aligned} $$

 $$ \begin{aligned}&\mathrm{cw~由需求(为)~例如:a(要)+svsa(变化)+cw(为)=asvcw(要改变为了*谁*)}\\&\mathrm{cy~至需求(给)~例如:o(将)+pvpa(力量)+cy(给)=opvcy(将帮助给予*谁*)}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{_φw~由发生(因)~例如:a(要)+tato(天空)+_\varphi w(因)=aφuφw(要因*情况*飞翔)}\\&\mathrm{_\varphi y~至发生(待)~例如:o(将)+tato(天空)+_\varphi y(待)=otaφy(将待*情况*飞翔)}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{vw~由位置(从)~例如:o(将)+~dal\varphi(车)+~vw(从)=~odal\varphi vw(将行驶从*哪里*)}\\&\mathrm{vy~至位置(到)~例如:i(正)+~varphio(时间)+~vy(到)=~i\varphi avy(一直等到*何时*)}\end{aligned} $$

<!-- Page 30 -->

名词的微语义变换:在不改变主词义的情况下给名词添加诸如 单复 疑问 褒贬 等微语义成分的变

例如:vavo( 人 )+ _r  (复数变换)= vavor (多个人;人们)

tato(天空)+ _n_ (褒义变换)= tanto (美好的天空;晴空)

lalo(世界)+ _ng_ (贬义变换)= langlo(悲哀的世界;地狱)

1.复数变换:在名词后加'r'(读[æ])表示该名词所指事物为两个以上的复数

例如:lvlu(物体)+ _r = lvlur(多个物体)

saso( 水 )+ _r = sasor( 多滴水 )

注意!在对一些个体不分明的事物进行复数变换时自动使用最小单位

例如:fafo( 风 )+ _r = fafor( 多丝风 )

2.任一变换:在名词首音节后加'r' 表示该名词所指事物为众多事物中的任意一个

例如:taso( 雨 )+ _r_= tarso(众多雨中的任意一滴雨)

vavo( 人 )+ _r_= varvo(众多人中的任意一个人)

注意!如果是单音节名词需要变换可以先转为两个重复音节

例如:xyv (鱼 )+ _r_= xyvryv(多条鱼中的任意一条)

3.每一变换:在名词首音节和尾音节后都加'r' 表示该名词所指事物为众多事物中的每个

例如:taso( 雨 )+ _r_r= tarsor(每一滴雨)

vavo( 人 )+ _r_r= varvor(每一个人)

4.疑问变换:重复名词首音节用以表示该名词所指事物的不确定性

例如:leli( 你 )+ le_ = leleli(谁*你*)

lilu( 他 )+ li_ = lililu(谁*他*)

lole( 我 )+ lo_ = lolole(谁*我*)

lulv(物体)+ lu_ = lululv(什么)

注意!由于同分类拟音借字有冲突的原因疑问变换不能再使用旧的简写形式

例如:leleli不能再简写成 lleli 而应简写成 l'leli

5.唯一变换:重复名词尾音节用以表示该名词所指事物的唯一性

例如:lole( 我 )+ _le = lolele(我自己)

lilu( 他 )+ _lu = lilulu(他自己)

lulv(物体)+ _lv = lulvlv(唯一物)

注意!由于同关系间缀有冲突的原因唯一变换不能再使用旧的简写形式

例如:lolele不能再写成 lolle 而应简写成 lol

6.愉快变换:在名词尾音节后加前鼻音'n' 表示该名词所指事物为让人感觉愉快的事物

例如:φαφο(时间)+ _n  = φαφο(让人愉快的时间)

gago(声音)+ _n  = gagon(让人愉快的声音)

注意!在礼貌用语中频繁地使用愉快变换

例如:lelin (你好:见到你让人愉快)

xoxen (谢谢:因为这我心愉快)

7.难过变换:在名词尾音节后加后鼻音'ng'表示该名词所指事物为让人感觉难过的事物

例如:φαφο(时间)+ _ng = φαφong(让人难过的时间)

gago(声音)+ _ng = gagong(让人难过的声音)

注意!在礼貌用语中有限地使用难过变换

例如:xoxeng (抱歉:因为这我心难过)

8.褒义变换:在名词首音节后加前鼻音'n' 表示该名词所指事物为好的事物

例如:lalo(世界)+ _n_ = lanlo (美好的世界:天堂)

wiwu( 脸 )+ _n_ = winwu (美丽的脸蛋    )

注意!褒义变换也被用于礼貌用语

例如:lenli(您)

9.贬义变换:在名词首音节后加后鼻音'ng'表示该名词所指事物为坏的事物

例如:lalo(世界)+ _ng_= langlo(悲哀的世界:地狱)

wiwu( 脸 )+ _ng_= wingwu(丑陋的脸蛋    )

10.动名变换:将名词首音节中的短元音替换为长元音表示该名词所指事物为活动中的事物

例如:saso(水)% _aa_ = saaso(流水)//'%'表示替换

taso(雨)% _aa_ = taaso(落雨)

注意!动态名词是表示活动事物的名词而不是动词

注意!如果是单音节名词需要变换可以先转为两个重复音节

例如:xyv(鱼)% _vv_ = xyvvyv(游鱼)

注意!不是所有名词的动名变换都有明确的意义

例如:kako(金)% _aa_   = kaako(???:具体意思看情况自行脑补)

lalo(世界)% _aa_ = laalo(???:具体意思看情况自行脑补)

<!-- Page 31 -->

11. 动态变换:将名词尾音节中的短元音替换为长元音表示该名词所指事物为事物的活动

例如:saso(水)% _oo = sasoo(水流)//'%'表示替换

    tas(雨)% _oo = tasoo(雨落)

注意!动态变换可以和动名变换重叠使用

例如:saasoo(流动水流)

12. 阴性变换:在名词尾加 m 表示该名词为阴性

例如:vavo(人)+ _m= vavom(女人)

    lilu(他)+ _m= lilum(她)

13. 模糊变换:在名词尾加 s 表示该名词所指事物的具体情况可被忽略

例如:vavo(人)+ _s= vavos(某人)

    lulv(物)+ _s= lulvs(某物)

注意!一些名词模糊化后可用作其他命名

例如:tajo(云)+ _s= tajos(云计算)

14. 未知变换:在名词尾加 x(读[ks])表示该名词所指事物为未知的

例如:xaxo(生命)+ _x= xaxox(未知生命)

    lulv(物体)+ _x= lulvx( 未知物 )

注意!一些名词未知化后可用作其他命名

例如:tato(天空)+ _x= tatox(某种操作系统名称)

<!-- Page 32 -->

## 第 15 节 动词微语义变换

动词的微语义变换:在不改变主词义的情况下给动词添加诸如 复数 询问 愉悦 等微语义成分的变换
例如:avφ(去坐下)+ _r_(复数变换)= arvφ(都坐下)
    avφ(去坐下)+ _n_(愉悦变换)= anvφ(请坐下)
    avφ(去坐下)+ a'_(询问变换)= a'avφ(要不要坐下)
1.复数变换:在动词头缀后加'r' (读[æ]) 表示该动作为两个以上主体的行动
例如:agu (让开)+ _r_ = argu (都让开)
    adalφ(上车)+ _r_ = ardalφ(都上车)
注意!复数变换可以和其他动词微语义变换叠加使用
例如:anrdalφ(请都上车)//但是一定不能读成 a'nr
2.愉悦变换:在动词的动词头缀后加前鼻音'n'
    来表示用一种轻松愉快的心情实施该动作
例如:avφ(要坐下)+ _n_(前鼻音)= anvφ(敬请坐下,愿意坐下)
    ovφ(将坐下)+ _n_(前鼻音)= onvφ(欢迎坐下,期待坐下)
    evφ(开始坐)+ _n_(前鼻音)= envφ(可以坐下,能够坐下)
    ivφ(正坐着)+ _n_(前鼻音)= invφ(愉快坐着,高兴坐着)
    uvφ(坐下了)+ _n_(前鼻音)= unvφ(终于坐下,成功坐下)
    φvφ(曾坐过)+ _n_(前鼻音)= φnvφ(有幸坐过,成功做过)
注意!在不同句型中愉悦变换的意思是不同
例如:在命令句中 anvφ 的意思是请坐 在描述句中 anvφ 的意思是愿意坐
3.难过变换:在动词的动词头缀后加后鼻音'ng'
    来表示用一种紧张难过的心情实施该动词作
例如:avφ(要坐下)+ _ng_(后鼻音)= angvφ(敢坐下)
    ovφ(将坐下)+ _ng_(后鼻音)= ongvφ(怕坐下)
4.询问变换:重复动词的动词头缀的首音节来表示询问
例如:a' _ + atato(动词:要飞翔)= a'atato(要不要飞翔)
    o' _ + otato(动词:将飞翔)= o'otato(会不会飞翔)
    e' _ + etato(动词:开始飞)= e'etato(可不可以飞)
    i' _ + itato(动词:正飞翔)= i'itato(在不在飞翔)
    u' _ + utato(动词:飞了 )= u'utato( 飞了没有 )
    φ' _ + φtato(动词:曾飞过)= φ'φtato( 飞过没有 )
5.可能性变换:在动词前(意向动词除外)加一个表示可能性的程度元音
    来表示对该动词发生可能性的判断 //详见《情态变换》
例如:ua(程度元音:表示可能性极大)+ otato(动词:将飞翔)= ua'otato(肯定会飞)
    ui(程度元音:表示可能性较大)+ otato(动词:将飞翔)= ui'otato(应该会飞)
    ei(程度元音:表示可能性较小)+ utato(动词:飞翔了)= ei'utato(也许飞了)
    eo(程度元音:表示可能性为零)+ φtato(动词:曾飞过)= eo'φtato(不曾飞过)
    ai(程度元音:表示可能性对半)+ otato(动词:将飞翔)= ai'otato(可能会飞)
6.必要性变换:在意向动词前加一个程度元音
    来表示对该动词实施的必要性判断 //详见《情态变换》
例如:ua(程度元音:表示必要性最大)+ atato(意向动词:要飞翔)= ua'atato(必须飞)
    ui(程度元音:表示必要性较大)+ atato(意向动词:要飞翔)= ui'atato(应该飞)
    ei(程度元音:表示必要性较小)+ atato(意向动词:要飞翔)= ei'atato(也许飞)
    eo(程度元音:表示必要性为零)+ atato(意向动词:要飞翔)= eo'atato(不要飞)
    ai(程度元音:表示必要性对半)+ atato(意向动词:要飞翔)= ai'atato(可以飞)

<!-- Page 33 -->

## 第 16 节 动词情态变换

*ID> Laloxv@aliyun.com

动词情态变换: Laloxv 语没有传统语言中的情态动词
    但 Laloxv 语可以通过对动词的微语义变换来给一般动词附着上情态成分
    在 Laloxv 语中实现传统语言中情态动词功能的微语义变换有以下几种
可能性变换:在动词前(意向动词除外)加一个表示 可能性程度 的程度元音
    来表示说话人对该动词描述情况出现的可能性判断
例如:ua(程度元音:表示可能性极大)+ otato(动词:将飞翔)= ua'otato(肯定会飞)
    ui(程度元音:表示可能性较大)+ otato(动词:将飞翔)= ui'otato(应该会飞)
    ei(程度元音:表示可能性较小)+ utato(动词:飞翔了)= ei'utato(也许飞了)
    eo(程度元音:表示可能性为零)+ φtato(动词:曾飞过)= eo'φtato(不曾飞过)
    ai(程度元音:表示可能性对半)+ otato(动词:将飞翔)= ai'otato(可能会飞)
必要性变换:在 意向动词 前加一个表示 必要性程度 的程度元音
    来表示说话人对该动词描述行为实施的必要性判断
例如:ua(程度元音:表示必要性最大)+ atato(意向动词:要飞翔)= ua'atato(必须飞)
    ui(程度元音:表示必要性较大)+ atato(意向动词:要飞翔)= ui'atato(应该飞)
    ei(程度元音:表示必要性较小)+ atato(意向动词:要飞翔)= ei'atato(也许飞)
    eo(程度元音:表示必要性为零)+ atato(意向动词:要飞翔)= eo'atato(不要飞)
    ai(程度元音:表示必要性对半)+ atato(意向动词:要飞翔)= ai'atato(可以飞)
愉悦变换:在动词的动词头缀后加前鼻音'n'
    来表示用一种轻松愉快的心情实施该动词
例如:avφ(要坐下)+ _n_(前鼻音)= anvφ(敬请坐下,愿意坐下)
    ovφ(将坐下)+ _n_(前鼻音)= onvφ(欢迎坐下,期待坐下)
    evφ(开始坐)+ _n_(前鼻音)= envφ(可以坐下,能够坐下)
    ivφ(正坐着)+ _n_(前鼻音)= invφ(愉快坐着,高兴坐着)
    uvφ(坐下了)+ _n_(前鼻音)= unvφ(终于坐下,成功坐下)
    φvφ(曾坐过)+ _n_(前鼻音)= φnvφ(有幸坐过,成功做过)
难过变换:在动词的动词头缀后加后鼻音'ng'
    来表示用一种紧张难过的心情实施该动词
例如:avφ(要坐下)+ _ng_(后鼻音)= angvφ(敢坐下)
    ovφ(将坐下)+ _ng_(后鼻音)= ongvφ(怕坐下)
询问变换:重复动词的动词头缀的首音节来表示询问
例如:a'_ + atato(动词:要飞翔)= a'atato(要不要飞翔)
    o'_ + otato(动词:将飞翔)= o'otato(会不会飞翔)
    e'_ + etato(动词:开始飞)= e'etato(可不可以飞)
    i'_ + itato(动词:正飞翔)= i'itato(在不在飞翔)
    u'_ + utato(动词:飞了 )= u'utato( 飞了没有 )
    φ'_ + φtato(动词:曾飞过)= φ'φtato( 飞过没有 )
注意!询问变换可以和褒义变换或贬义变换叠加使用
例如:a'_ + anvφ(愿意坐下)= a'anvφ(愿不愿坐下)
    a'_ + angvφ( 敢坐下)= a'angvφ(敢不敢坐下)
注意!必要性变换可以和褒义变换或贬义变换叠加使用
    ua(程度元音:表示可能性最大)+ antato(愿意飞翔)= ua'antato(肯定愿意飞)
    ua(程度元音:表示可能性最大)+ angtato( 敢飞翔)= ua'angtato(肯定敢飞)

程度元音的可能性含义表：

eo(表示可能性为零:不能 )

ia(表示可能性最小:万一 )

ao(表示可能性极小:     )

ei(表示可能性较小:也许 )

ie(表示可能性偏小:     )

ai(表示可能性对半:可能 )

iu(表示可能性偏大:     )

ui(表示可能性较大:应该 )

ou(表示可能性极大:     )

ua(表示可能性最大:肯定 )

程度元音的必要性含义表：

eo(表示必要性为零:不要 )

ia(表示必要性最小:不必 )

ao(表示必要性极小:    )

ei(表示必要性较小:不应 )

ie(表示必要性偏小:    )

ai(表示必要性对半:可以 )

iu(表示必要性偏大:    )

ui(表示必要性较大:应该 )

ou(表示必要性极大:    )

ua(表示必要性最大:必须 )

<!-- Page 34 -->

汉语常用情态动词 的 Laloxv 情态变换 对应表://字符'~'代表动词被省略的其他与情态无关的部分

必须,得 :对应 ua'a~
该,应该 :对应 ui'a~
会,可能 :对应 ai'o~, ai'e~, ai'i~, ai'u~ ,ai'φ~
能,能够 :对应 on~
要 :对应 a~
可以 :对应 ai'a~
敢 :对应 ang~
想 :对应 on~
愿意 :对应 an~
肯定 :对应 ua'o~, ua'e~, ua'i~, ua'u~ ,ua'φ~
可能会 :对应 ui'o~, ui'e~, ui'i~, ui'u~ ,ui'φ~
要不要 :对应 a'a~
愿不愿 :对应 a'an~
能不能 :对应 o'on~
会不会 :对应 o'o~
敢不敢 :对应 a'ang~
可不可以:对应 e'en~
应不应该:对应 ui'a'a~

<!-- Page 35 -->

## 第 17 节 名词篇

基本名词:由单个意音基础词根构成的名词
例如:tato(天空) dado(大地) fafo(风) lvla(范围)

组合名词:由两个基础词根组合而成的名词
例如:taso(雨)= tato(天空)+ saso(水)= taso(天水)
cajo(烟)= caco(火)+ jajo(气)= cajo(火气)
vata(社会)= vavo(人)+ tvta(组织)= vata(人组织)
pɒrv(军队)= pɒ(武装)+ rurv(群体)= pɒrv(武装群)

扩充名词:通过给一个组合名词添加基础词根扩充而来的名词
例如:tasoto(下雨天)= taso(雨)+ tato(天空)= tasoto(雨天)
vacajo(人烟)= vavo(人)+ cajo(烟)= vacajo(人烟)

单字名词:由单个分类拟音借字构成名词
例如:rsu(树) xmao(猫) tta(塔) tceg(城) ttig(庭)

合字名词:由多个分类拟音借字组合而成的名词
例如:czayv(炸鱼)= cza(炸)+ xyv(鱼)
ckaoji(烤鸡)= ckao(烤)+ xji(鸡)
ktiesi(铁丝)= ktie(铁)+ lsi(丝)
xbaomao(豹猫)= xbao(豹)+ xmao(猫)

混合名词:由意音基础词根和分类拟音借字混合组成的名词
例如:sazg7(水鬼)= saso(水)+ zgui(鬼)->替换ui为7
shesc (河水)= she (河)+ saso(水)->替换o为c
taittr(高塔)= tai (高)+ tta(塔) ->替换a为r

音借名词:通过分类拟音借词从其他语言中借来的名词
例如:rrtabaco(烟叶)= rr(分类:叶)+ tabaco(西班牙语:烟叶)
rrlif(树叶)= rr(分类:叶)+ lif(英语:树叶的拟音)
dlbas(客车)= dl(分类:车)+ bas(法语:客车的拟音)
dltaksi(出租车)= dl(分类:车)+ taksi(英语:TAXI的拟音)

借动字名:由单个关联拟音借动字构成的动作名
例如:hoth(手推) dokc(脚跨) lofr(身翻) toyc(头仰)

借动名词:由关联拟音借动字和其他词组成的名词
例如:liglvo(跪者)= ligl(身跪)+ vavo(人)

着色名词:由表示颜色的程度元音和意音基础词根组合而来的名词
例如:uito(蓝天)= ui(蓝)+ tato(天空)= uito(蓝天)
aono(红土)= ao(红)+ nano(土 )= aono(红土)
aoxiso(赤血)= ao(红)+ xiso(血)= aoxiso(红血)

阶段名词:由意音基础词根和表示阶段的程度元音组合而来的名词
例如:çaua(最终)= φαφο(时间)+ ua(程度元音:终)= φaua(时间最终)
vaia(婴儿)= vavo(人 )+ ia(程度元音:始)= vaia(初生婴儿)

关联名词:通过关系间缀连接两个词素构成的名词
例如:mahpo(双亲 )= mamo(妈)+ h(和:关系间缀)+ papo(爸)
matmo(外婆 )= mamo(妈)+ t(上:关系间缀)+ mamo(妈)
sadlφ(潜艇 )= saso(水)+ d(下:关系间缀)+ lφ(机器)
yafvo(外星人)= yayo(星)+ f(外:关系间缀)+ vavo(人)

形转名词:由形容词转换而来的名词
例如:aoqe(红色)= aoqy(红色的)->替换y为e
aore( 二 )= aory(两个的)->替换y为e
aose(辣味)= aosy(辣味的)->替换y为e
ieze(矩形)= iezy(矩形的)->替换y为e

<!-- Page 36 -->

Laloxv 语常用单词表：

 $$ \mathrm{yalo}(\text{宇宙})=\mathrm{yayo}(\text{星})+\mathrm{lalo}(\text{世界})=\mathrm{yalo}(\text{星世界}) $$

 $$ \mathrm{yato}(\text{星空})=\mathrm{yayo}(\text{星})+\mathrm{tato}(\text{天空})=\mathrm{yato}(\text{星天空}) $$

 $$ \mathrm{yata}(\text{星系})=\mathrm{yayo}(\text{星})+\mathrm{tvta}(\text{组织})=\mathrm{yata}(\text{星组织}) $$

 $$ \mathrm{yaha}(\text{星际})=\mathrm{yayo}(\text{星})+\mathrm{hvha}(\text{距离})=\mathrm{yaha}(\text{星距离}) $$

 $$ \mathrm{yano}(\text{星尘})=\mathrm{yayo}(\text{星})+\mathrm{nano}(\text{土})=\mathrm{yano}(\text{星土}) $$

 $$ \mathrm{yaqo}(\text{星光})=\mathrm{yayo}(\text{星})+\mathrm{qaqo}(\text{光})=\mathrm{yaqo}(\text{星光}) $$

 $$ \mathrm{yahv}(\text{星链})=\mathrm{yayo}(\text{星})+\mathrm{huhv}(\text{连接})=\mathrm{yahv}(\text{星连接}) $$

 $$ \mathrm{yahv}(\text{星座})=\mathrm{yayo}(\text{星})+\mathrm{huhv}(\text{组合})=\mathrm{yahv}(\text{星组合}) $$

 $$ \mathrm{yarv}(\text{星群})=\mathrm{yayo}(\text{星})+\mathrm{rurv}(\text{群体})=\mathrm{yarv}(\text{星群}) $$

 $$ \mathrm{sakv}(\text{冰})=\mathrm{saso}(\text{水})+\mathrm{kukv}(\text{固体})=\mathrm{sakv}(\text{水固体}) $$

 $$ \mathrm{nakv}(\text{石})=\mathrm{nano}(\text{土})+\mathrm{kukv}(\text{固体})=\mathrm{nakv}(\text{土固体}) $$

 $$ \mathrm{cakv}(\text{瓷})=\mathrm{caco}(\text{火})+\mathrm{kukv}(\text{固体})=\mathrm{cakv}(\text{火固体}) $$

 $$ qakv(\text{晶})=qaqo(\text{光})+kukv(\text{固体})=qakv(\text{光固体}) $$

 $$ \mathrm{rakv}(\text{煤})=\mathrm{raro}(\text{木})+\mathrm{nakv}(\text{石})=\mathrm{rakv}(\text{木石}) $$

 $$ \mathrm{jano}(\text{尘})=\mathrm{jajo}(\text{气})+\mathrm{nano}(\text{土})=\mathrm{jano}(\text{气}\pm) $$

 $$ \mathrm{fano}(\text{沙})=\mathrm{fafo}(\text{风})+\mathrm{nano}(\text{土})=\mathrm{fano}(\text{风土}) $$

 $$ \mathrm{sano}(\text{泥})=\mathrm{saso}(\text{水})+\mathrm{nano}(\text{土})=\mathrm{sano}(\text{水土}) $$

 $$ \mathrm{kano}(\text{锈})=\mathrm{kako}(\text{金})+\mathrm{nano}(\text{土})=\mathrm{kano}(\text{金土}) $$

 $$ \mathrm{rano}(\text{屑})=\mathrm{raro}(\text{木})+\mathrm{nano}(\text{土})=\mathrm{rano}(\text{木土}) $$

 $$ \mathrm{kuno}(\text{水泥})=\mathrm{kukv}(\text{凝固})+\mathrm{nano}(\text{土})=\mathrm{kuno}(\text{凝固土}) $$

 $$ \mathrm{puno}(\text{碱土})=\mathrm{pupv}(\text{阳极})+\mathrm{nano}(\text{土})=\mathrm{puno}(\text{阳土}) $$

 $$ \mathrm{muno}(\text{酸土})=\mathrm{mumv}(\text{阴极})+\mathrm{nano}(\text{土})=\mathrm{muno}(\text{阴土}) $$

 $$ \mathrm{pumv}(\text{磁体})=\mathrm{pupv}(\text{阳极})+\mathrm{mumv}(\text{阴极})=\mathrm{pumv}(\text{阳阴})/(\text{稳定磁体}) $$

 $$ \mathrm{mupv}(\text{电波})=\mathrm{mumv}(\text{阴极})+\mathrm{pupv}(\text{阳极})=\mathrm{mupv}(\text{阴阳})/(\text{不稳定磁体~电磁波}) $$

 $$ \mathrm{tvno}(\text{盐})=\mathrm{tvta}(\text{共同})+\mathrm{nano}(\text{土})=\mathrm{tvno}(\text{共土})//\text{化合物} $$

 $$ \varphi\mathrm{uno}(\text{矿})=\varphi\mu\varphi\nu(\text{源头})+\mathrm{nano}(\text{土})=\varphi\mathrm{uno}(\text{源头土}) $$

 $$ \mathrm{fino}(\text{垢})=\mathrm{fifu}(\text{肤})+\mathrm{nano}(\text{土})=\mathrm{fino}(\text{肤土}) $$

 $$ \mathrm{nino}(\text{屎})=\mathrm{ninu}(\text{腹})+\mathrm{nano}(\text{土})=\mathrm{nino}(\text{腹土}) $$

 $$ \mathrm{qino}(\text{眼屎})=\mathrm{qiqu}(\text{眼})+\mathrm{nano}(\text{土})=\mathrm{qino}(\text{眼土}) $$

 $$ \mathrm{taso}(\text{雨})=\mathrm{tato}(\text{天})+\mathrm{saso}(\text{水})=\mathrm{taso}(\text{天水}) $$

 $$ \mathrm{faso}(\text{露})=\mathrm{fafo}(\text{风})+\mathrm{saso}(\text{水})=\mathrm{faso}(\text{风水}) $$

 $$ \mathrm{naso}(\text{泥浆})=\mathrm{nano}(\text{土})+\mathrm{saso}(\text{水})=\mathrm{naso}(\text{土水}) $$

 $$ \mathrm{raso}(\text{汁})=\mathrm{raro}(\text{木})+\mathrm{saso}(\text{水})=\mathrm{raso}(\text{木水}) $$

 $$ \mathrm{caso}(\text{岩浆})=\mathrm{caco}(\text{火})+\mathrm{saso}(\text{水})=\mathrm{caso}(\text{火水}) $$

 $$ \mathrm{kaso}(\text{熔金})=\mathrm{kako}(\text{金})+\mathrm{saso}(\text{水})=\mathrm{kaso}(\text{金水}) $$

 $$ \mathrm{puso}(\text{碱液})=\mathrm{pupv}(\text{阳性})+\mathrm{saso}(\text{水})=\mathrm{puso}(\text{阳水}) $$

 $$ \mathrm{muso}(\text{酸液})=\mathrm{mumv}(\text{阴性})+\mathrm{saso}(\text{水})=\mathrm{muso}(\text{阴水}) $$

 $$ \mathrm{xiso}(\text{ 血 })=\mathrm{xixu}(\text{ 心 })+\mathrm{saso}(\text{ 水 })=\mathrm{xiso}(\text{ 心水 }) $$

 $$ \mathrm{fiso}(\text{汗})=\mathrm{fifu}(\text{肤})+\mathrm{saso}(\text{水})=\mathrm{fiso}(\text{肤水}) $$

 $$ \mathrm{qiso}(\text{泪})=\mathrm{qiqu}(\text{眼})+\mathrm{saso}(\text{水})=\mathrm{qiso}(\text{眼水}) $$

 $$ \mathrm{ciso}(\text{涎})=\mathrm{cicu}(\text{口})+\mathrm{saso}(\text{水})=\mathrm{ciso}(\text{口水}) $$

 $$ fvso(\text{油})=fvfa(\text{异})+saso(\text{水})=fvso(\text{异水})//不溶于水的水 $$

 $$ nvso(\text{液})=nvna(\text{同})+saso(\text{水})=nvso(\text{同水})//\text{可溶于水的水} $$

 $$ \mathrm{kuso}(\text{胶水})=\mathrm{kukv}(\text{凝固})+\mathrm{saso}(\text{水})=\mathrm{kuso}(\text{凝固水}) $$

 $$ \mathrm{sako}(\text{水银})=\mathrm{saso}(\text{水})+\mathrm{kako}(\text{金})=\mathrm{sako}(\text{水金}) $$

 $$ \mathrm{qako}(\text{黄金})=\mathrm{qaqo}(\text{光})+\mathrm{kako}(\text{金})=\mathrm{qako}(\text{光金}) $$

 $$ \mathrm{zako}(\text{白银})=\mathrm{zazo}(\text{影})+\mathrm{kako}(\text{金})=\mathrm{zako}(\text{影金}) $$

 $$ \mathrm{cajo}(\text{烟})=\mathrm{caco}(\text{火})+\mathrm{jajo}(\text{气})=\mathrm{cajo}(\text{火气}) $$

 $$ \mathrm{najo}(\text{霾})=\mathrm{nano}(\text{土})+\mathrm{jajo}(\text{气})=\mathrm{najo}(\text{土气}) $$

 $$ \mathrm{tajo}(\text{云})=\mathrm{tato}(\text{天})+\mathrm{jajo}(\text{气})=\mathrm{tajo}(\text{天气}) $$

 $$ \mathrm{fajo}(\text{风气})=\mathrm{fafo}(\text{风})+\mathrm{jajo}(\text{气})=\mathrm{fajo}(\text{风气}) $$

 $$ \mathrm{vajo}(\text{人气})=\mathrm{vavo}(\text{人})+\mathrm{jajo}(\text{气})=\mathrm{vajo}(\text{人气}) $$

<!-- Page 37 -->

$$ \begin{aligned}jijo(\mathrm{呼吸})=jiju(\mathrm{鼻})+jajo(\mathrm{气})=jijo(\mathrm{鼻气})\\xijo(\mathrm{情绪})=xixu(\mathrm{心})+jajo(\mathrm{气})=xijo(\mathrm{心气})\end{aligned} $$

 $$ \varphi\mathrm{afo}(\text{潮流})=\varphi\mathrm{afo}(\text{时})+\mathrm{fafo}(\text{流})=\varphi\mathrm{afo}(\text{时流}) $$

 $$ \mathrm{hafo}(\text{电流})=\mathrm{haho}(\text{电})+\mathrm{fafo}(\text{流})=\mathrm{hafo}(\text{电流}) $$

 $$ \mathrm{qafo}(\text{光风})=\mathrm{qaqo}(\text{光})+\mathrm{fafo}(\text{风})=\mathrm{qafo}(\text{光风})//\text{太阳风} $$

 $$ \mathrm{safo}(\text{水流})=\mathrm{saso}(\text{水})+\mathrm{fafo}(\text{流})=\mathrm{safo}(\text{水流}) $$

 $$ \mathrm{nafo}(\text{土流})=\mathrm{nano}(\text{土})+\mathrm{fafo}(\text{流})=\mathrm{nafo}(\text{泥石流}) $$

 $$ \mathrm{jafo}(\text{气流})=\mathrm{jajo}(\text{气})+\mathrm{fafo}(\text{流})=\mathrm{jafo}(\text{气流}) $$

 $$ \mathrm{vafo}(\text{人流})=\mathrm{vavo}(\text{人})+\mathrm{fafo}(\text{流})=\mathrm{vafo}(\text{人流}) $$

 $$ \mathrm{lufo}(\text{物流})=\mathrm{lulv}(\text{物})+\mathrm{fafo}(\text{流})=\mathrm{lufo}(\text{物流}) $$

 $$ \mathrm{kaqo}(\text{金光})=\mathrm{kako}(\text{金})+\mathrm{qaqo}(\text{光})=\mathrm{kaqo}(\text{金光})/(\text{高反光}) $$

 $$ \mathrm{raqo}(\text{木光})=\mathrm{raro}(\text{木})+\mathrm{qaqo}(\text{光})=\mathrm{raqo}(\text{木光})//\text{低反光} $$

 $$ \mathrm{caqo}(\text{火光})=\mathrm{caco}(\text{火})+\mathrm{qaqo}(\text{光})=\mathrm{caqo}(\text{火光}) $$

 $$ \mathrm{haqo}(\text{闪光})=\mathrm{haho}(\text{电})+\mathrm{qaqo}(\text{光})=\mathrm{haqo}(\text{电光}) $$

 $$ \mathrm{faqo}(\text{风光})=\mathrm{fafo}(\text{流})+\mathrm{qaqo}(\text{景})=\mathrm{faqo}(\text{流景})/(\text{车窗外流动的风景}) $$

 $$ \begin{aligned}&\mathrm{taqo}(\text{极光})=\mathrm{tato}(\text{大})+\mathrm{qaqo}(\text{光})=\mathrm{taqo}(\text{大光})\\&\mathrm{kyqo}(\text{激光})=\mathrm{kyka}(\text{恒})+\mathrm{qaqo}(\text{光})=\mathrm{kyqo}(\text{恒光})\end{aligned} $$

 $$ \varphi u\varphi o(\text{发光})=\varphi u\varphi v(\text{源})+qa\varphi o(\text{光})=\varphi u\varphi o(\text{源光}) $$

 $$ \mathrm{buqo}(\text{反光})=\mathrm{bubv}(\text{反面})+\mathrm{gago}(\text{光})=\mathrm{buqo}(\text{反光}) $$

 $$ \mathrm{zaqo}(\text{荧光})=\mathrm{zazo}(\text{影})+\mathrm{qaqo}(\text{光})=\mathrm{zaqo}(\text{影光}) $$

 $$ \mathrm{gvqo}(\text{朦胧})=\mathrm{gvga}(\text{模糊})+\mathrm{qaqo}(\text{光})=\mathrm{gvqo}(\text{模糊光}) $$

 $$ \mathrm{xiqo}(\text{希望})=\mathrm{xixu}(\text{心})+\mathrm{qaqo}(\text{光})=\mathrm{xiqo}(\text{心光}) $$

 $$ \mathrm{qiqo}(\text{眼光})=\mathrm{qiqu}(\text{眼})+\mathrm{qaqo}(\text{光})=\mathrm{qiqo}(\text{眼光}) $$

 $$ \mathrm{bvqo}(\text{影像})=\mathrm{bvba}(\text{间接})+\mathrm{qaqo}(\text{景})=\mathrm{bvqo}(\text{间接景}) $$

 $$ \mathrm{bvgo}(\text{传言})=\mathrm{bvba}(\text{间接})+\mathrm{gago}(\text{声})=\mathrm{bvgo}(\text{间接声}) $$

 $$ \mathrm{bvfa}(\text{代号})=\mathrm{bvba}(\text{间接})+\mathrm{fvfa}(\text{名})=\mathrm{bvfa}(\text{间接名}) $$

 $$ bvlv(\text{筹码})=bvba(\text{间接})+lulv(\text{物})=bvlv(\text{间接物})//\text{多义词~设计} $$

 $$ \mathrm{bvvo}(\text{代表})=\mathrm{bvba}(\text{间接})+\mathrm{vavo}(\text{人})=\mathrm{bvvo}(\text{间接人})//\text{或}\text{媒人} $$

 $$ \mathrm{bvma}(\text{哲学})=\mathrm{bvba}(\text{间接})+\mathrm{mvma}(\text{认知})=\mathrm{bvma}(\text{间接认知}) $$

 $$ \mathrm{bvbo}(\text{知识})=\mathrm{bvba}(\text{间接})+\mathrm{babo}(\text{记忆})=\mathrm{bvbo}(\text{间接记忆}//\mathrm{bvboyv}(\text{科学})) $$

 $$ \mathrm{wvbo}(\text{经验})=\mathrm{wvwa}(\text{直接})+\mathrm{babo}(\text{记忆})=\mathrm{wvbo}(\text{直接记忆}) $$

 $$ bvha(\mathrm{影响})=bvba(\mathrm{间接})+hvha(\mathrm{关系})=bvha(\mathrm{间接关系}) $$

 $$ \mathrm{wvha}(\text{作用})=\mathrm{wvwa}(\text{直接})+\mathrm{hvha}(\text{关系})=\mathrm{wvha}(\text{直接关系}) $$

 $$ \mathrm{bvra}(\text{变量})=\mathrm{bvba}(\text{间接})+\mathrm{rvra}(\text{数量})=\mathrm{bvra}(\text{间接数}) $$

 $$ \mathrm{wvra}(\text{常量})=\mathrm{wvwa}(\text{直接})+\mathrm{rvra}(\text{数量})=\mathrm{wvra}(\text{直接数}) $$

 $$ \varphi\mathrm{alo}(\text{时代})=\varphi\mathrm{a}\varphi\mathrm{o}(\text{时})+\mathrm{lalo}(\text{世界})=\varphi\mathrm{alo}(\text{时世界}) $$

 $$ \mathrm{valo}(\text{世间})=\mathrm{vavo}(\text{人})+\mathrm{lalo}(\text{世界})=\mathrm{valo}(\text{人世界}) $$

 $$ \mathrm{talo}(\text{天界})=\mathrm{tato}(\text{天})+\mathrm{lalo}(\text{世界})=\mathrm{talo}(\text{天世界}) $$

 $$ \mathrm{xalo}(\text{自然})=\mathrm{xaxo}(\text{生物})+\mathrm{lalo}(\text{世界})=\mathrm{xalo}(\text{生物界}) $$

 $$ \mathrm{qulo}(\text{空间})=\mathrm{quqv}(\text{空})+\mathrm{lalo}(\text{空间})=\mathrm{qulo}(\text{空空间}) $$

 $$ \mathrm{xilo}(\text{精神})=\mathrm{xixu}(\text{心})+\mathrm{lalo}(\text{世界})=\mathrm{xilo}(\text{心世界}) $$

 $$ \mathrm{xilo}(\text{心理})=\mathrm{xixu}(\text{心})+\mathrm{lalo}(\text{世界})=\mathrm{xilo}(\text{心世界}) $$

 $$ \mathrm{xilo}(\text{梦})=\mathrm{xixu}(\text{心})+\mathrm{lalo}(\text{世界})=\mathrm{xilo}(\text{心世界}) $$

 $$ \mathrm{tilo}(\text{思想})=\mathrm{titu}(\text{脑})+\mathrm{lalo}(\text{世界})=\mathrm{tilo}(\text{脑世界}) $$

 $$ \mathrm{xito}(\text{梦想})=\mathrm{xixu}(\text{心})+\mathrm{tato}(\text{天空})=\mathrm{xito}(\text{心天空}) $$

 $$ \mathrm{tito}(\text{想象})=\mathrm{titu}(\text{脑})+\mathrm{tato}(\text{天空})=\mathrm{tito}(\text{脑天空}) $$

 $$ \varphi\mathrm{alv}(\mathrm{时段})=\varphi\mathrm{a}\varphi\mathrm{o}(\mathrm{时})+\mathrm{l}\mathrm{ul}\mathrm{v}(\mathrm{体})=\varphi\mathrm{al}\mathrm{v}(\mathrm{时}\mathrm{体}) $$

 $$ \mathrm{valv}(\text{人体})=\mathrm{vavo}(\text{人})+\mathrm{lulv}(\text{体})=\mathrm{valv}(\text{人体}) $$

 $$ \mathrm{silv}(\text{肉体})=\mathrm{sisu}(\text{肉})+\mathrm{lulv}(\text{体})=\mathrm{silv}(\text{肉体}) $$

 $$ \mathrm{falv}(\text{流体})=\mathrm{fafo}(\text{流})+\mathrm{lulv}(\text{体})=\mathrm{falv}(\text{流体}) $$

 $$ \mathrm{salv}(\text{液体})=\mathrm{saso}(\text{水})+\mathrm{lulv}(\text{体})=\mathrm{salv}(\text{水体}) $$

 $$ \mathrm{jalv}(\text{气体})=\mathrm{jajo}(\text{气})+\mathrm{lulv}(\text{体})=\mathrm{jalv}(\text{气体}) $$

 $$ \mathrm{nalv}(\text{粉末})=\mathrm{nano}(\text{土})+\mathrm{lulv}(\text{体})=\mathrm{nalv}(\text{土体}) $$

 $$ \mathrm{qalv}(\text{光体})=\mathrm{qaqo}(\text{光})+\mathrm{lulv}(\text{体})=\mathrm{qalv}(\text{光体})//\text{发光体} $$

 $$ \mathrm{ralv}(\text{木体})=\mathrm{raro}(\text{木})+\mathrm{lulv}(\text{体})=\mathrm{ralv}(\text{木体})//\text{有机体} $$

 $$ \mathrm{calv}(\text{火体})=\mathrm{caco}(\text{火})+\mathrm{lulv}(\text{体})=\mathrm{calv}(\text{火体})//\text{等离子体} $$

 $$ \mathrm{walv}(\text{实体})=\mathrm{wawo}(\text{现实})+\mathrm{lulv}(\text{体})=\mathrm{walv}(\text{实体}) $$

 $$ \mathrm{halv}(\text{导体})=\mathrm{haho}(\text{电})+\mathrm{lulv}(\text{体})=\mathrm{halv}(\text{电体}) $$

<!-- Page 38 -->

$$ \mathrm{qulv}(\text{透体})=\mathrm{quqv}(\text{通透})+\mathrm{lulv}(\text{体})=\mathrm{qulv}(\text{通透体}) $$

 $$ \mathrm{zulv}(\text{绝缘})=\mathrm{zuzv}(\text{阻碍})+\mathrm{lulv}(\text{体})=\mathrm{zulv}(\text{阻碍体})//\text{障碍物} $$

 $$ \mathrm{bvlv}(\text{设计})=\mathrm{bvba}(\text{信息})+\mathrm{lulv}(\text{体})=\mathrm{bvlv}(\text{信息体}) $$

 $$ \mathrm{dvlv}(\text{单元})=\mathrm{dvda}(\text{基本})+\mathrm{lulv}(\text{体})=\mathrm{dvlv}(\text{基本体}) $$

 $$ \mathrm{hulv}(\text{结构})=\mathrm{huhv}(\text{组合})+\mathrm{lulv}(\text{体})=\mathrm{hulv}(\text{组合体}) $$

 $$ \mathrm{tvlv}(\text{组织})=\mathrm{tvta}(\text{共同})+\mathrm{lulv}(\text{体})=\mathrm{tvlv}(\text{共同体}) $$

 $$ \mathrm{vala}(\text{国家})=\mathrm{vavo}(\text{人})+\mathrm{lvla}(\text{范围})=\mathrm{vala}(\text{人范围}) $$

 $$ \mathrm{vata}(\text{社会})=\mathrm{vavo}(\text{人})+\mathrm{tvta}(\text{共同})=\mathrm{vata}(\text{人共同}) $$

 $$ \mathrm{lita}(\text{协调})=\mathrm{lilu}(\text{身})+\mathrm{tvta}(\text{共同})=\mathrm{lita}(\text{身共同}) $$

 $$ \mathrm{yuta}(\text{系统})=\mathrm{yuyv}(\text{分支})+\mathrm{tvta}(\text{共同})=\mathrm{yuta}(\text{支}\text{共}\text{同}) $$

 $$ \mathrm{ruta}(\text{阵列})=\mathrm{rurv}(\text{群体})+\mathrm{tvta}(\text{共同})=\mathrm{ruta}(\text{群共同}) $$

 $$ \mathrm{filu}(\text{裸体})=\mathrm{fifu}(\text{肤})+\mathrm{lilu}(\text{身})=\mathrm{filu}(\text{肤身}) $$

 $$ \mathrm{ha\varphi o}(\text{瞬间})=\mathrm{haho}(\text{闪})+\mathrm{\varphi a\varphi o}(\text{时间})=\mathrm{ha\varphi o}(\text{闪时间}) $$

 $$ \mathrm{ca\phi o(危机)=caco(火)+\phi a\phi o(时间)=ca\phi o(火时间)} $$

 $$ \mathrm{ta\varphi o(一天)=tato(天)+\varphi\alpha\varphi o(时间)=ta\varphi o(天时间)} $$

 $$ \mathrm{da\varphi o(年)=dado(地)+\varphi a\varphi o(时间)=da\varphi o(地时间)} $$

 $$ \mathrm{sa\varphi o(月)=saso(水)+\varphi\alpha\varphi o(时间)=sa\varphi o(水时间)} $$

 $$ \mathrm{qa\phi o(白天)=qa\phi o(光)+qa\phi o(时间)=qa\phi o(光时间)} $$

 $$ \mathrm{za\varphi o(夜晚)=zazo(影)+\varphi\alpha\varphi o(时间)=z\alpha\varphi o(影时间)} $$

 $$ \mathrm{xa\varphi o(活钟)=xaxo(生物)+\varphi\varphi o(时间)=xa\varphi o(生物时)//生物钟} $$

 $$ \mathrm{funv}(\text{界限})=\mathrm{fufv}(\text{外部})+\mathrm{nunv}(\text{内部})=\mathrm{funv}(\text{外之内}) $$

 $$ \mathrm{lunv}(\text{物质})=\mathrm{lulv}(\text{物体})+\mathrm{nunv}(\text{实质})=\mathrm{lunv}(\text{物质}) $$

 $$ \mathbf{luxv}(\text{核心})=\mathbf{lulv}(\text{物体})+\mathbf{xuxv}(\text{中心})=\mathbf{luxv}(\text{物中心}) $$

 $$ pvxv(平衡)=pvpa(力量)+xuxv(中心)=pvxv(力中心) $$

 $$ qaxv(\text{焦点})=qaqo(\text{光})+xuxv(\text{中心})=qaxv(\text{光中心}) $$

 $$ \mathrm{faxv}(\text{风眼})=\mathrm{fafo}(\text{风})+\mathrm{xuxv}(\text{中心})=\mathrm{faxv}(\text{风中心}) $$

 $$ xaxv(灵魂)=xaxo(生命)+xuxv(中心)=xaxv(命中心) $$

 $$ \mathrm{svxv}(\text{轴心})=\mathrm{svsa}(\text{变化})+\mathrm{xuxv}(\text{中心})=\mathrm{svxv}(\text{变中心}) $$

 $$ \mathbf{huxv}(\text{中枢})=\mathbf{huhv}(\text{连接})+\mathbf{xuxv}(\text{中心})=\mathbf{xuhv}(\text{连接心}) $$

 $$ svpa(动力)=svsa(变化)+pvpa(力量)=svpa(变量) $$

 $$ \mathrm{hurv}(\text{网络})=\mathrm{huhv}(\text{连接})+\mathrm{rurv}(\text{群体})=\mathrm{hurv}(\text{连接群}) $$

 $$ \mathrm{taxo}(\text{鸟类})=\mathrm{tato}(\text{天空})+\mathrm{xaxo}(\text{生物})=\mathrm{taxo}(\text{天生物}) $$

 $$ \mathrm{daxo}(\text{兽类})=\mathrm{dado}(\text{地})+\mathrm{xaxo}(\text{生物})=\mathrm{daxo}(\text{地生物}) $$

 $$ \mathrm{saxo}(\text{鱼类})=\mathrm{saso}(\text{水})+\mathrm{xaxo}(\text{生物})=\mathrm{saxo}(\text{水生物}) $$

 $$ \mathrm{naxo}(\text{虫类})=\mathrm{nano}(\text{土})+\mathrm{xaxo}(\text{生物})=\mathrm{naxo}(\text{土生物}) $$

 $$ \mathrm{faxo}(\text{飞虫})=\mathrm{fafo}(\text{风})+\mathrm{xaxo}(\text{生物})=\mathrm{faxo}(\text{风生物}) $$

 $$ \mathrm{xa\varphi v(神灵)=xaxo(生命)+\varphi u\varphi v(源头)=xa\varphi v(生命源)} $$

 $$ \mathrm{sa\varphi v(水源)=saso(水)+\varphi u\varphi v(源头)=sa\varphi v(水源)} $$

 $$ \mathrm{qa\phi v(光源)=qaqo(光)+\phi u\phi v(源头)=qa\phi v(光源)} $$

 $$ \mathrm{ga\varphi v}(\text{声源})=\mathrm{gago}(\text{声音})+\mathrm{\varphi u\varphi v}(\text{源头})=\mathrm{ga\varphi v}(\text{声源}) $$

 $$ \mathrm{ha\varphi v}(\text{电源})=\mathrm{haho}(\text{电})+\varphi\mathrm{u\varphi v}(\text{源头})=\mathrm{ha\varphi v}(\text{电源}) $$

 $$ \mathrm{lu\varphi v}(\text{起源})=\mathrm{lulv}(\text{物})+\varphi\mathrm{u\varphi v}(\text{源头})=\mathrm{lu\varphi v}(\text{物源}) $$

 $$ \mathrm{ruhv}(\text{链})=\mathrm{rurv}(\text{重复})+\mathrm{huhv}(\text{连接})=\mathrm{ruhv}(\text{重复连}) $$

 $$ \mathrm{huyv}(\text{中断})=\mathrm{huhv}(\text{连接})+\mathrm{yuyv}(\text{分离})=\mathrm{huyv}(\text{连接分离}) $$

 $$ \mathrm{huvv}(\text{节点})=\mathrm{huhv}(\text{连接})+\mathrm{vuvv}(\text{位置})=\mathrm{huvv}(\text{连接位置}) $$

 $$ \mathrm{svka}(\text{规律})=\mathrm{svsa}(\text{变化})+\mathrm{kvka}(\text{恒定})=\mathrm{svka}(\text{变之恒}) $$

 $$ \mathbf{kvsa}(\text{节奏})=\mathbf{kvka}(\text{恒定})+\mathbf{svsa}(\text{变化})=\mathbf{kvsa}(\text{恒之变}) $$

 $$ \mathrm{kvya}(\text{惯性})=\mathrm{kvka}(\text{恒定})+\mathrm{yvya}(\text{指向})=\mathrm{kvya}(\text{恒向}) $$

 $$ \mathrm{sado}(\text{沼泽})=\mathrm{saso}(\text{水})+\mathrm{dado}(\text{地})=\mathrm{sado}(\text{水地}) $$

 $$ \mathrm{qudo}(\text{洞穴})=\mathrm{quqv}(\text{通透})+\mathrm{dado}(\text{地})=\mathrm{qudo}(\text{通透地}) $$

 $$ \mathrm{yudo}(\text{岛屿})=\mathrm{yuyv}(\text{分离})+\mathrm{dado}(\text{地})=\mathrm{yudo}(\text{分离地}) $$

 $$ \mathrm{tudo}(\text{山})=\mathrm{tutv}(\text{顶部})+\mathrm{dado}(\text{地})=\mathrm{tudo}(\text{顶部地})//\mathrm{tdsan}(\text{山}) $$

 $$ \mathrm{dudo}(\text{谷})=\mathrm{dudv}(\text{底部})+\mathrm{dado}(\text{地})=\mathrm{dudo}(\text{底部地})//\mathrm{ddgu}(\text{谷}) $$

 $$ \mathrm{tado}(\text{空岛})=\mathrm{tato}(\text{天空})+\mathrm{dado}(\text{地})=\mathrm{tado}(\text{浮空岛}) $$

 $$ \mathrm{caro}(\text{木炭})=\mathrm{caco}(\text{火})+\mathrm{raro}(\text{木})=\mathrm{caro}(\text{火木}) $$

 $$ \mathrm{naro}(\text{朽木})=\mathrm{nano}(\text{土})+\mathrm{raro}(\text{木})=\mathrm{naro}(\text{土木}) $$

<!-- Page 39 -->

$$ \mathrm{raco}(\text{火柴})=\mathrm{raro}(\text{木})+\mathrm{caco}(\text{火})=\mathrm{raco}(\text{木火}) $$

 $$ \mathrm{haco}(\text{电火})=\mathrm{haho}(\text{电})+\mathrm{caco}(\text{火})=\mathrm{haco}(\text{电火})//\text{火花塞} $$

 $$ \mathrm{kaco}(\text{燧石})=\mathrm{kako}(\text{金})+\mathrm{caco}(\text{火})=\mathrm{kaco}(\text{金火}) $$

 $$ \mathrm{taho}(\text{闪电})=\mathrm{tato}(\text{天})+\mathrm{haho}(\text{电})=\mathrm{taho}(\text{天电}) $$

 $$ \mathrm{lugo}(\text{响})=\mathrm{lulv}(\text{物体})+\mathrm{gago}(\text{声})=\mathrm{lugo}(\text{物}\text{声} $$

 $$ \mathrm{xago}(\text{鸣})=\mathrm{xaxo}(\text{生物})+\mathrm{gago}(\text{声})=\mathrm{xago}(\text{生物声}) $$

 $$ \mathrm{pvgo}(\text{吼})=\mathrm{pvpa}(\text{力量})+\mathrm{gago}(\text{声})=\mathrm{pvgo}(\text{力声}) $$

 $$ \mathrm{gigo}(\text{耳鸣})=\mathrm{gigu}(\text{耳})+\mathrm{gago}(\text{声})=\mathrm{gigo}(\text{耳声}) $$

 $$ \mathrm{bugo}(\text{回声})=\mathrm{bubv}(\text{反面})+\mathrm{gago}(\text{声})=\mathrm{bugo}(\text{回声})/(\mathrm{buwgo}) $$

 $$ \mathrm{nigo}(\text{饥饿})=\mathrm{ninu}(\text{腹})+\mathrm{gago}(\text{声})=\mathrm{nigo}(\text{腹声}) $$

 $$ \mathrm{xigo}(\text{愿望})=\mathrm{xixu}(\text{心})+\mathrm{gago}(\text{声})=\mathrm{xigo}(\text{心声}) $$

 $$ \mathrm{qaru}(\text{光芒})=\mathrm{qaqo}(\text{光})+\mathrm{riru}(\text{毛})=\mathrm{qaru}(\text{光毛}) $$

 $$ \mathrm{garu}(\text{噪声})=\mathrm{gago}(\text{声})+\mathrm{riru}(\text{毛})=\mathrm{garu}(\text{声毛}) $$

 $$ \mathrm{caru}(\text{火苗})=\mathrm{caco}(\text{火})+\mathrm{riru}(\text{毛})=\mathrm{caru}(\text{火毛}) $$

 $$ \mathrm{luru}(\text{杂质})=\mathrm{lulv}(\text{物})+\mathrm{riru}(\text{毛})=\mathrm{luru}(\text{物毛}) $$

 $$ \mathrm{saru}(\text{泡沫})=\mathrm{saso}(\text{水})+\mathrm{riru}(\text{毛})=\mathrm{saru}(\text{水毛}) $$

 $$ \mathrm{riro}(\text{草})=\mathrm{riru}(\text{毛})+\mathrm{raro}(\text{木})=\mathrm{riro}(\text{毛木}) $$

 $$ \mathrm{rido}(\text{草地})=\mathrm{riro}(\text{草})+\mathrm{dado}(\text{地})=\mathrm{rido}(\text{草地}) $$

 $$ \mathrm{faya}(\text{风向})=\mathrm{fafo}(\text{风})+\mathrm{yvya}(\text{指向})=\mathrm{faya}(\text{风向}) $$

 $$ \mathrm{saya}(\text{流向})=\mathrm{saso}(\text{水})+\mathrm{yvya}(\text{指向})=\mathrm{saya}(\text{水向}) $$

 $$ \mathrm{qaya}(\text{趋光})=\mathrm{qaqo}(\text{光})+\mathrm{yvya}(\text{指向})=\mathrm{qaya}(\text{光向}) $$

 $$ \mathrm{vaya}(\text{政治})=\mathrm{vavo}(\text{人})+\mathrm{yvya}(\text{指向})=\mathrm{vaya}(\text{人向}) $$

 $$ \mathrm{gvya}(\text{抽象})=\mathrm{gvga}(\text{模糊})+\mathrm{yvya}(\text{指向})=\mathrm{gvya}(\text{模糊向}) $$

 $$ \mathrm{jva}(\text{导向})=\mathrm{jvja}(\text{精确})+\mathrm{yvva}(\text{指向})=\mathrm{jva}(\text{精确向}) $$

 $$ yuya(\text{属性})=yuyv(\text{分支})+yvya(\text{指向})=yuya(\text{分支向}) $$

 $$ \mathrm{buya}(\text{反向})=\mathrm{bubv}(\text{反面})+\mathrm{yvya}(\text{指向})=\mathrm{buya}(\text{反向}) $$

 $$ xiya(态度)=xixu(心)+yvya(指向)=xiya(心向) $$

 $$ \mathrm{buxu}(\text{厌恶})=\mathrm{bubv}(\text{反面})+\mathrm{xixu}(\text{心})=\mathrm{buxu}(\text{反心}) $$

 $$ \mathrm{vana}(\text{人类})=\mathrm{vavo}(\text{人})+\mathrm{nvna}(\text{类})=\mathrm{vana}(\text{人类}) $$

 $$ \mathrm{rutv}(\text{级})=\mathrm{rurv}(\text{重复})+\mathrm{tutv}(\text{顶部})=\mathrm{rutv}(\text{重复顶}) $$

 $$ \mathrm{hutv}(\text{梯})=\mathrm{huhv}(\text{连接})+\mathrm{tutv}(\text{顶部})=\mathrm{hutv}(\text{连接顶}) $$

 $$ \mathrm{hudv}(\text{阶})=\mathrm{huhv}(\text{连接})+\mathrm{dudv}(\text{底部})=\mathrm{hudv}(\text{连接底}) $$

 $$ \mathrm{tudv}(\text{撑})=\mathrm{tutv}(\text{顶部})+\mathrm{dudv}(\text{底部})=\mathrm{tudv}(\text{顶在底}) $$

 $$ \mathrm{dutv(压)=dudv(底部)+tutv(顶部)=dutv(底在顶)} $$

 $$ \mathrm{tuhv}(\text{吊})=\mathrm{tutv}(\text{顶部})+\mathrm{huhv}(\text{连接})=\mathrm{tuhv}(\text{顶连接}) $$

 $$ \mathrm{duhv}(\text{挂})=\mathrm{dudv}(\text{底部})+\mathrm{huhv}(\text{连接})=\mathrm{duhv}(\text{底连接}) $$

 $$ \mathrm{quzv}(\text{过滤})=\mathrm{quqv}(\text{通透})+\mathrm{zuzv}(\text{阻碍})=\mathrm{quzv}(\text{通阻}) $$

 $$ \mathrm{zuqv}(\text{滤过})=\mathrm{zuzv}(\text{阻碍})+\mathrm{quqv}(\text{通透})=\mathrm{zuqv}(\text{阻通}) $$

 $$ \mathrm{vuka}(\text{静止})=\mathrm{vuvv}(\text{位置})+\mathrm{kvka}(\text{恒定})=\mathrm{vuka}(\text{位定}) $$

 $$ \mathrm{vusa}(\text{运动})=\mathrm{vuvv}(\text{位置})+\mathrm{svsa}(\text{变化})=\mathrm{vusa}(\text{位变}) $$

 $$ jvvv(\mathrm{定位})=jvja(\mathrm{精确})+vuvv(\mathrm{位置})=jvvv(\mathrm{精确位置}) $$

 $$ \mathrm{cvja}(\text{商业})=\mathrm{cvca}(\text{需求})+\mathrm{jvja}(\text{方向})=\mathrm{cvja}(\text{需求向}) $$

 $$ \mathrm{cvlv}(\text{商品})=\mathrm{cvca}(\text{需求})+\mathrm{lulv}(\text{物体})=\mathrm{cvlv}(\text{需求体}) $$

 $$ \mathrm{cvxv}(\text{市场})=\mathrm{cvca}(\text{需求})+\mathrm{xuxv}(\text{中心})=\mathrm{cvxv}(\text{需求中心}) $$

 $$ \mathrm{fayo}(\text{流星})=\mathrm{fafo}(\text{流})+\mathrm{yayo}(\text{星})=\mathrm{fayo}(\text{流星}) $$

 $$ \mathrm{qayo}(\text{太阳})=\mathrm{qaqo}(\text{光})+\mathrm{yayo}(\text{星})=\mathrm{qayo}(\text{光星}) $$

 $$ \mathrm{zayo}(\text{月亮})=\mathrm{zazo}(\text{光})+\mathrm{yayo}(\text{星})=\mathrm{zayo}(\text{影星}) $$

 $$ \mathrm{dayo}(\text{地球})=\mathrm{dado}(\text{地})+\mathrm{yayo}(\text{星})=\mathrm{dayo}(\text{地星})//\mathrm{dy'diqiou} $$

 $$ \mathrm{guyo}(\text{卫星})=\mathrm{gugv}(\text{旁})+\mathrm{yayo}(\text{星})=\mathrm{guyo}(\text{旁星})/(\mathrm{aguyoy}) $$

 $$ \mathrm{luda}(\text{原子})=\mathrm{lulv}(\text{物体})+\mathrm{dvda}(\text{基本})=\mathrm{luda}(\text{物基本}) $$

 $$ \mathrm{lida}(\text{细胞})=\mathrm{lilu}(\text{身体})+\mathrm{dvda}(\text{基本})=\mathrm{lida}(\text{身基本}) $$

 $$ \mathrm{rvda}(\text{量子})=\mathrm{rvra}(\text{数量})+\mathrm{dvda}(\text{基本})=\mathrm{rvda}(\text{量基本}) $$

 $$ \mathrm{hada}(\text{电子})=\mathrm{haho}(\text{电})+\mathrm{dvda}(\text{基本})=\mathrm{hada}(\text{电基本}) $$

 $$ \mathrm{qada}(\text{光子})=\mathrm{qaqo}(\text{光})+\mathrm{dvda}(\text{基本})=\mathrm{qada}(\text{光基本}) $$

 $$ \mathrm{nuda}(\text{质子})=\mathrm{nunv}(\text{实质})+\mathrm{dvda}(\text{基本})=\mathrm{nuda}(\text{实质基本}) $$

<!-- Page 40 -->

$$ \mathrm{xuda}(\text{中子})=\mathrm{xuxv}(\text{中性})+\mathrm{dvda}(\text{基本})=\mathrm{xuda}(\text{中性基本}) $$

 $$ \mathrm{mvda}(\text{感元})=\mathrm{mvma}(\text{感知})+\mathrm{dvda}(\text{基本})=\mathrm{mvda}(\text{神经元}) $$

 $$ \mathrm{wvda}(\text{笔画})=\mathrm{wvwa}(\text{标记})+\mathrm{dvda}(\text{基本})=\mathrm{wvda}(\text{标记基本}) $$

 $$ rvwa(数字)=rvra(数量)+wvwa(标记)=rvwa(数量标记) $$

 $$ bvwa(文字)=bvba(信息)+wvwa(标记)=bvwa(信息标记) $$

 $$ \mathrm{dvwa}(\text{字符})=\mathrm{dvda}(\text{基本})+\mathrm{wvwa}(\text{标记})=\mathrm{dvwa}(\text{基本标记}) $$

 $$ \mathrm{dvra}(\text{单位})=\mathrm{dvda}(\text{基本})+\mathrm{rvra}(\text{数量})=\mathrm{dvra}(\text{基本量}) $$

 $$ t\mathrm{itv}(\text{头顶})=\mathrm{titu}(\text{头})+\mathrm{tutv}(\text{顶部})=\mathrm{titv}(\text{头顶部}) $$

 $$ \mathrm{tibu}(\text{后脑})=\mathrm{titu}(\text{头})+\mathrm{bibu}(\text{背部})=\mathrm{tibu}(\text{头背}) $$

 $$ \begin{aligned}&\mathrm{tixu(入月)=tixu(入)+xixu(月)=tixu(入月)}\\&\mathrm{tixu(大脑)=tixu(头)+xixu(哭官)=tixu(头哭官)}\end{aligned} $$

 $$ \mathrm{tiyu}(\text{触角})=\mathrm{titu}(\text{头})+\mathrm{yiyu}(\text{肢体})=\mathrm{tiyu}(\text{头肢体}) $$

 $$ tihu(\text{颈部})=titu(\text{头})+hihu(\text{关节})=tihu(\text{头关节}) $$

 $$ \mathrm{wigu}(\text{脸颊})=\mathrm{wiwu}(\text{脸})+\mathrm{gigu}(\text{两侧})=\mathrm{wigu}(\text{脸两侧}) $$

 $$ w\mathrm{i}j\mathrm{u}(\text{颧骨})=\mathrm{w}\mathrm{i}\mathrm{w}\mathrm{u}(\text{脸})+\mathrm{j}\mathrm{i}j\mathrm{u}(\text{凸起})=\mathrm{w}\mathrm{i}j\mathrm{u}(\text{脸凸起}) $$

 $$ \mathrm{litu}(\text{肩膀})=\mathrm{lilu}(\text{身})+\mathrm{titu}(\text{顶端})=\mathrm{litu}(\text{身顶端}) $$

 $$ \mathrm{hilu}(\text{手臂})=\mathrm{hihu}(\text{手})+\mathrm{lilu}(\text{主干})=\mathrm{hilu}(\text{手主干}) $$

 $$ \mathrm{hipu}(\text{后臂})=\mathrm{hihu}(\text{手})+\mathrm{pipu}(\text{粗端})=\mathrm{hipu}(\text{手粗端}) $$

 $$ \mathrm{hiju}(\text{肘})=\mathrm{hihu}(\text{手})+\mathrm{jiju}(\text{凸起})=\mathrm{hiju}(\text{手凸起}) $$

 $$ \begin{aligned}&\pi\iota\phi u(\text{腋胄})=\pi\iota nu(\text{手})+\phi\tau\phi u(\text{凹胄})=\pi\iota\phi u(\text{手凹胄})\\&\mathrm{hidu}(\text{腕})=\mathrm{hihu}(\text{手})+\mathrm{didu}(\text{底端})=\mathrm{hidu}(\text{手底端})\end{aligned} $$

 $$ \mathrm{hibu}(\text{手背})=\mathrm{hihu}(\text{手})+\mathrm{bibu}(\text{背部})=\mathrm{hibu}(\text{手背部}) $$

 $$ \mathrm{hiwu}(\text{手掌})=\mathrm{hihu}(\text{手})+\mathrm{wiwu}(\text{面部})=\mathrm{hiwu}(\text{手面部}) $$

 $$ yidu(\text{指根})=yiu(\text{指})+idu(\text{底端})=yidu(\text{指底端}) $$

 $$ y\mathrm{i}j\mathrm{u}(\text{指尖})=\mathrm{y}\mathrm{i}\mathrm{y}\mathrm{u}(\text{指})+\mathrm{j}\mathrm{i}j\mathrm{u}(\text{凸起})=\mathrm{y}\mathrm{i}j\mathrm{u}(\text{指凸起}) $$

 $$ yiku(\text{指骨})=yiyu(\text{指})+kiku(\text{骨})=yiku(\text{指骨}) $$

 $$ \begin{aligned}x_{i}lu(\text{胸部})=x_{i}xu(\text{胸})+x_{i}lu(\text{主干})=x_{i}lu(\text{胸主干})\end{aligned} $$

 $$ x_{1}gu(两肋)=x_{1}xu(胸)+g_{1}gu(两侧)=x_{1}gu(胸两侧) $$

 $$ \mathrm{xinu}(\text{胸腔})=\mathrm{xixu}(\text{胸})+\mathrm{ninu}(\text{腔})=\mathrm{xinu}(\text{胸腔}) $$

 $$ x\mathrm{i}w\mathrm{u}(\text{胸膛})=\mathrm{x}\mathrm{i}x\mathrm{u}(\text{胸})+\mathrm{w}\mathrm{i}w\mathrm{u}(\text{前面})=\mathrm{x}\mathrm{i}w\mathrm{u}(\text{胸前面}) $$

 $$ \mathrm{xiku}(\text{肋骨})=\mathrm{xixu}(\text{胸})+\mathrm{kiku}(\text{骨})=\mathrm{xiku}(\text{胸骨}) $$

 $$ \mathrm{nixu}(\text{ 肝 })=\mathrm{ninu}(\text{ 腹 })+\mathrm{xixu}(\text{ 器官 })=\mathrm{nixu}(\text{ 腹器官 }) $$

 $$ \mathrm{nibu}(\text{后腰})=\mathrm{ninu}(\text{腹})+\mathrm{bibu}(\text{背部})=\mathrm{nibu}(\text{腹背部}) $$

 $$ vibu(\text{臀部})=vivu(\text{胯})+bibu(\text{背部})=vibu(\text{胯背部}) $$

 $$ \mathrm{vinu}(\text{盆腔})=\mathrm{vivu}(\text{胯})+\mathrm{ninu}(\text{腔})=\mathrm{vinu}(\text{胯腔}) $$

 $$ \mathrm{dilu}(\text{腿})=\mathrm{didu}(\text{脚})+\mathrm{lilu}(\text{主干})=\mathrm{dilu}(\text{脚主干}) $$

 $$ \mathrm{qid\varphi(管路)=qiqu(孔)+d\varphi(路)=qid\varphi(孔路)} $$

 $$ \mathrm{qud}\phi(\text{通道})=\mathrm{quqv}(\text{通透})+\mathrm{d}\phi(\text{路})=\mathrm{qud}\phi(\text{通透路}) $$

 $$ kvd\varphi(\text{轨道})=kvka(\text{恒定})+\quad d\varphi(\text{路})=kvd\varphi(\text{恒定路}) $$

 $$ \mathrm{yal}\phi(\text{飞船})=\mathrm{yayo}(\text{ 星 })+\mathrm{l}\phi(\text{ 机器 })=\mathrm{yal}\phi(\text{ 星机器 }) $$

 $$ \mathrm{tal}\varphi(\text{飞机})=\mathrm{tato}(\text{天})+\mathrm{1}\varphi(\text{机器})=\mathrm{tal}\varphi(\text{天机器}) $$

 $$ \mathrm{da1\varphi(车)=dado(地)+1\varphi(机器)=da1\varphi(地机器)} $$

 $$ \mathrm{sal}\varphi(\mathrm{船})=\mathrm{saso}(\mathrm{船})+\mathrm{l}\varphi(\mathrm{机器})=\mathrm{sal}\varphi(\mathrm{水机器}) $$

 $$ b\mathrm{v}1\varphi(\mathrm{电脑})=b\mathrm{v}ba(\mathrm{信息})+1\varphi(\mathrm{机器})=b\mathrm{v}1\varphi(\mathrm{信息机}) $$

 $$ \mathrm{yap\phi}(\text{星舰})=\mathrm{yayo}(\text{星})+\mathrm{p\phi}(\text{武器})=\mathrm{yap\phi}(\text{星武器}) $$

 $$ \mathrm{dap\phi(战车)=dado(地)+p\phi(武器)=dap\phi(地武器)} $$

 $$ \mathrm{sap\phi(军舰)=saso(水)+p\phi(武器)=sap\phi(水武器)} $$

 $$ yux\phi(\text{零件})=yuyv(\text{分离})+x\phi(\text{器件})=yux\phi(\text{分离件}) $$

 $$ hvx\phi(\mathrm{组件})=h\mathrm{hva}(\mathrm{组合})+x\phi(\mathrm{器件})=hvx\phi(\mathrm{组合件}) $$

 $$ \mathrm{sax}\phi(\text{水机})=\mathrm{saso}(\text{水})+\mathrm{x}\phi(\text{器件})=\mathrm{sax}\phi(\text{水器件}) $$

<!-- Page 41 -->

$$ \mathrm{cax}\varphi(\text{火机})=\mathrm{caco}(\text{火})+\mathrm{x}\varphi(\text{器件})=\mathrm{cax}\varphi(\text{火器件}) $$

 $$ \mathrm{qax\varphi(灯)=qaqo(光)+x\varphi(器件)=qax\varphi(光器件)} $$

 $$ \mathrm{hax\varphi(电机)=haho(电)+x\varphi(器件)=hax\varphi(电器件)} $$

 $$ \mathrm{pvx\varphi(引擎)=pvpa(力量)+x\varphi(器件)=pvx\varphi(力器件)} $$

 $$ \mathrm{luf}\phi(\text{包装})=\mathrm{lulv}(\text{物体})+\mathrm{f}\phi(\text{衣服})=\mathrm{luf}\phi(\text{物}\text{衣}) $$

 $$ \mathrm{lif\varphi(衣服)=lilu(身体)+f\varphi(衣服)=lif\varphi(身衣)} $$

 $$ \mathrm{hif}\varphi(\text{手套})=\mathrm{hihu}(\text{手})+\mathrm{f}\varphi(\text{衣服})=\mathrm{hif}\varphi(\text{手衣}) $$

 $$ \mathrm{tif}\varphi(\text{帽子})=\mathrm{titu}(\text{头})+\mathrm{f}\varphi(\text{衣服})=\mathrm{tif}\varphi(\text{头衣}) $$

 $$ qif\varphi(眼罩)=qiqu(眼)+f\varphi(衣服)=qif\varphi(眼衣) $$

 $$ \mathrm{cif}\varphi(\text{口罩})=\mathrm{cicu}(\text{ 嘴 })+\mathrm{f}\varphi(\text{ 衣服 })=\mathrm{cif}\varphi(\text{ 嘴衣 }) $$

 $$ \mathrm{gif}\varphi(\text{耳套})=\mathrm{gigu}(\text{耳})+\mathrm{f}\varphi(\text{衣服})=\mathrm{gif}\varphi(\text{耳衣}) $$

 $$ \mathrm{dif}\varphi(\text{鞋子})=\mathrm{didu}(\text{脚})+\mathrm{f}\varphi(\text{衣服})=\mathrm{dif}\varphi(\text{脚衣}) $$

 $$ vif\varphi(\text{裤子})=\mathrm{vivu}(\text{ 胯 })+\mathrm{f}\varphi(\text{衣服})=\mathrm{vif}\varphi(\text{ 胯衣 }) $$

 $$ \mathrm{daf}\phi(\text{地毯})=\mathrm{dado}(\text{地})+\mathrm{f}\phi(\text{衣服})=\mathrm{daf}\phi(\text{ 地衣 }) $$

 $$ \mathrm{can}\varphi(\text{火炉})=\mathrm{caco}(\text{火})+\mathrm{n}\varphi(\text{容器})=\mathrm{can}\varphi(\text{火容器}) $$

 $$ \mathrm{san}\varphi(\text{水罐})=\mathrm{saso}(\text{水})+\mathrm{n}\varphi(\text{容器})=\mathrm{san}\varphi(\text{水容器}) $$

 $$ \mathrm{han}\phi(\text{电容})=\mathrm{haho}(\text{电})+\mathrm{n}\phi(\text{容器})=\mathrm{han}\phi(\text{电容器}) $$

 $$ \mathrm{nan\varphi(花盆)=nano(土)+~n\varphi(容器)=nan\varphi(土容器)} $$

 $$ \mathrm{jan}\varphi(\text{气球})=\mathrm{jajo}(\text{气})+\mathrm{n}\varphi(\text{容器})=\mathrm{jan}\varphi(\text{气容器}) $$

 $$ \mathrm{sun}\varphi(\text{软包})=\mathrm{susv}(\text{软体})+\mathrm{n}\varphi(\text{容器})=\mathrm{sun}\varphi(\text{软容器}) $$

 $$ \mathrm{bvh\varphi(手机)=bvba(信息)+h\varphi(柄)=bvh\varphi(信息柄)} $$

 $$ \mathrm{cah}\varphi(\text{火把})=\mathrm{caco}(\text{火})+\mathrm{h}\varphi(\text{柄})=\mathrm{cah}\varphi(\text{火柄}) $$

 $$ \begin{aligned}&\mathrm{Fah\phi(扇子)=faro(风)=h\phi(柄)=Fah\phi(风柄)}\\&\mathrm{qah\phi(手电)=qaqo(光)+h\phi(柄)=qah\phi(光柄)}\end{aligned} $$

 $$ \mathrm{gah\varphi(话筒)=gago(声音)+h\varphi(柄)=gah\varphi(声音柄)} $$

 $$ \mathrm{hvh\varphi(尺子)=hvh\alpha(距离)+h\varphi(柄)=hvh\varphi(距离柄)} $$

 $$ \mathrm{bvb\varphi(图书)=bvba(信息)+b\varphi(记录)=bvb\varphi(信息录)} $$

 $$ \mathrm{fuk}\varphi(\text{价格})=\mathrm{fufv}(\text{外部})+\mathrm{k}\varphi(\text{价值})=\mathrm{fuk}\varphi(\text{外部价值}) $$

 $$ \mathrm{nuk}\varphi(\text{成本})=\mathrm{nunv}(\text{内部})+\mathrm{k}\varphi(\text{价值})=\mathrm{nuk}\varphi(\text{内部价值}) $$

 $$ \mathrm{k\varphi ja(经济)=~k\varphi(价值)+~jvja(方向)=~k\varphi ja(价值向)} $$

 $$ k\varphi\mathrm{lv}(\text{资产})=\quad k\varphi(\text{价值})+\mathrm{lulv}(\text{物体})=\quad k\varphi\mathrm{lv}(\text{价值体}) $$

 $$ \mathrm{k\varphi ra(资本)=k\varphi(价值)+rvra(数量)=k\varphi ra(价值量)} $$

 $$ \mathrm{k\phi cv(负债)=k\phi(价值)+cucv(空缺)=k\phi cv(价值空缺)} $$

 $$ \mathrm{k\varphi sa(金融)=k\varphi(价值)+svsa(变化)=k\varphi sa(价值变化)} $$

 $$ \mathrm{k\varphi da(货币)=k\varphi(价值)+dvda(基本)=k\varphi da(价值基本)} $$

 $$ \mathrm{k\phi wa(标价)=k\phi(价值)+wvwa(标记)=k\phi wa(价值标记)} $$

 $$ k\varphi b\varphi(\mathrm{债券})=k\varphi(\mathrm{价值})+b\varphi(\mathrm{记录})=k\varphi b\varphi(\mathrm{价值记录}) $$

 $$ n\phi h\varphi(\text{勺子})=n\varphi(\text{容器})+h\varphi(\text{柄})=n\phi h\varphi(\text{容器柄}) $$

 $$ b\phi h\varphi(\mathrm{笔})=b\varphi(\mathrm{记录})+h\varphi(\mathrm{柄})=b\varphi h\varphi(\mathrm{记录柄}) $$

 $$ \mathrm{curodo}(\text{荒地})=\mathrm{cucv}(\text{空缺})+\mathrm{raro}(\text{木})+\mathrm{dado}(\text{地})=\mathrm{curodo}(\text{缺木地}) $$

 $$ \mathrm{cusodo}(\text{沙漠})=\mathrm{cucv}(\text{空缺})+\mathrm{saso}(\text{水})+\mathrm{dado}(\text{地})=\mathrm{cusodo}(\text{缺水地}) $$

 $$ \mathrm{cuxodo}(\text{荒漠})=\mathrm{cucv}(\text{空缺})+\mathrm{xaxo}(\text{生命})+\mathrm{dado}(\text{地})=\mathrm{cuxodo}(\text{缺少生命之地}) $$

 $$ \mathrm{cuvrd0}(\text{荒野})=\mathrm{cuv}(\text{空缺})+\mathrm{vavo}(\text{人})+\mathrm{dado}(\text{地})=\mathrm{cuvodo}(\text{缺人地}) $$

 $$ \mathrm{cuxolu}(\text{ 尸体 })=\mathrm{cucv}(\text{ 空缺 })+\mathrm{xaxo}(\text{ 生命 })+\mathrm{lilu}(\text{ 身体 })=\mathrm{cuxolu}(\text{ 缺少生命之体 }) $$

 $$ \mathrm{cuxoxa}(\text{死地})=\mathrm{cucv}(\text{空缺})+\mathrm{xaxo}(\text{生命})+\mathrm{xvxa}(\text{区域})=\mathrm{cuxola}(\text{缺少生命之区域}) $$

 $$ \mathrm{cufoxa}(\text{无风带})=\mathrm{cucv}(\text{空缺})+\mathrm{fafo}(\text{风})+\mathrm{xvxa}(\text{区域})=\mathrm{cufola}(\text{无风区域}) $$

<!-- Page 42 -->

## 第 18 节 代词篇

空代词:用来表示没有人或没有东西的代词
结构:由表示没有的词根 cucv(缺少)加上 vavo(人) lulv(物) wawo(情况)组成
例如:cucv(缺少)+ vavo( 人 )= cuvo(没有人)
    cucv(缺少)+ lulv( 物 )= culv(没东西)
    cucv(缺少)+ wawo(情况)= cuwo(没什么)

他代词:用来表示其他人或其他东西的代词
结构:由表示其他的词根 fufv(外部)加上 vavo(人) lulv(物) wawo(情况)组成
例如:fufv(外部)+ vavo( 人 )= fuvo(其他的人)
    fufv(外部)+ lulv( 物 )= fulv(其他东西)
    fufv(外部)+ wawo(情况)= fuwo(其他情况)

源代词:用来表示动作的发起者的代词
注意!因为 Laloxv 语的基础词根本身就含有你我他的代词成分
    所以可以直接使用完整的基础词根兼作源代词用
例如:lole(名词:我的身体,发端代词:我 )
    leli(名词:你的身体,发端代词:你 )
    lilu(名词:他的身体,发端代词:他 )
    lulv(名词:物体    ,发端代词:其 )//人事物动物通用代词
    hohe(名词:我的手    ,发端代词:我手)
    dedi(名词:你的脚    ,发端代词:你脚)

目标代词:用来表示动作的目的端的代词
注意!目标代词是源代词的尾音节
例如:le(收端代词:我 )
    li(收端代词:你 )
    lu(收端代词:他 )
    lv(收端代词:其 )//人事物动物通用代词
    he(收端代词:我手)
    di(收端代词:你脚)

远指代词:用来指代较远位置或较远位置上事物的代词
例如:la(那)
    ta(上面那)
    da(下面那)
    wa(前面那)
    ba(后面那)
复数:lar(那些)
    tar(上面那些)
    dar(下面那些)
    war(前面那些)
    bar(后面那些)
疑问:lala(哪里)
    tata(上面哪里)
    dada(下面哪里)
    wawa(前面哪里)
    baba(后面哪里)

近指代词:用来指代较近位置或较近位置上事物的代词
例如:lo(这)
    to(上面这)
    do(下面这)
    wo(前面这)
    bo(后面这)
复数:lor(这些)
    tor(上面这些)
    dor(下面这些)
    wor(前面这些)
    bor(后面这些)

<!-- Page 43 -->

引用代词:用来引用前文中提及或现实环境中的人 事 物的代词

    结构:由引用标注词加名词组成

    例如:lav( 远引用标注词 )+ vavo( 人 )= lavvo( 那人 )

        lov( 近引用标注词 )+ lulv( 物 )= lovlv( 这东西 )

        lav( 远引用标注词 )+ saso( 水 )= lavso( 那水 )

        lov( 近引用标注词 )+ lalo(世界)= lovlo( 这世界 )

        tav(上向远引用标注词)+ tato(天空)= tavto(上面那天空)

        dov(下向近引用标注词)+ dado(大地)= dovdo(下面这大地)

        wov(前向近引用标注词)+ wawo(情况)= wovwo(前面这情况)

    复数:lavvo(那人)+ r(复数变换)lavvor(那些人们)=

实例代词:用来举例的代词

    结构:由实例标注词加名词组成

    例如:lve(实例标注词)+ vavo(人)= lvevo( 有人 )

        lve(实例标注词)+ lulv(物)= lvelv(有东西)

模糊代词:用来模糊指代的代词

    结构:由表示模糊的基础词根加名词或代词组成

    例如:gvga(模糊)+ vavo(人)= gvvo(某人)

        gvga(模糊)+ lulv(物)= gvlv(某物)

        gvga(模糊)+ φαφο(时)= gvφο(某时)

修饰代词:自带数量,范围,程度等修饰成分的代词

    结构:由形名词根加上名词或代词组成

    例如:cai(少)+ vavo( 人 )= caivo( 少数人 )//可以写成 caivor

        rai(多)+ wawo(情况)= raiwo(多数情况)

        rao(仅)+ lulv( 物 )= raolv(一些东西)

        rua(全)+ vavo( 人 )= ruavo( 所有人 )

        tai(高)+ leli( 你 )= taili( 在上 )

        dai(低)+ lole( 我 )= daile( 在下 )

        lai(大)+ leli( 你 )= laili( 大人 )

        xai(小)+ lole( 我 )= xaile( 小人 )

        tai(高)+ vavo( 人 )= taivo( 高人 )

着色代词:带有用来表示主观偏见或当前情绪状态的色彩成分的代词

    结构:由一个表示颜色的程度元音加上代词组成

    例如:eo(空色)+ leli(你)= eoli(空色你:无足轻重的你:    )

        ua(黑色)+ leli(你)= uali(黑色你:可恶该死的你:混蛋 )

        ie(黄色)+ leli(你)= ieli(黄色你:亲切温柔的你:亲爱的)

    注意!如果被着色的是 lole(我)则表示说话者当前的情绪状态

    例如:ao(红色)+ lole(我)= aole(红色我:愤怒生气的我)

        ai(绿色)+ lole(我)= aile(绿色我:恶心想吐的我)

        ou(紫色)+ lole(我)= oule(紫色我:恐惧濒死的我)

        ua(黑色)+ lole(我)= uale(黑色我:腹黑阴险的我)

        eo(空色)+ lole(我)= eole(空色我:无辜无害的我)

角色代词:带有身份 年龄 性别 等信息的代词

    结构:由一个称呼阶段名词加上代词组成

    例如:maou(大娘)+ lole(我)= maoule(大娘我,老身我)

        vaei(儿童)+ leli(你)= vaeili(孩子你,娃娃你)

        paui(大叔)+ lilu(他)= pauilu(大叔他,叔叔我)

        paou(大爷)+ lole(我)= paoule(大爷我,老夫我)

阶段代词:用来表示在事件中所处不同阶段的代词

    结构:由代词加上表示阶段的程度元音组成

    例如:lole(我)+ ia(程度元音:最初)= loia(最初我)

        leli(你)+ ua(程度元音:最终)= leua(最终你)

        lilu(他)+ ai(程度元音:期中)= liai(期中他)

    注意!阶段人称代词只能是源代词

<!-- Page 44 -->

物主代词:在 Laloxv 语中没有物主代词
    其功能已经被物主形容词代替了
例如:lole(我)+ ny(物主形容词尾)= lony(物主形容词:我的)
    leli(你)+ ny(物主形容词尾)= leny(物主形容词:你的)
    lilu(他)+ ny(物主形容词尾)= liny(物主形容词:他的)

及身代词：用来指代与身体或感官关联的人 事物的代词

结构:由物主形容词加vavo(人) wawo(情况) lulv(物) 组成

例如:lony( 我的 )+ lulv( 物 )= lolv( 我的东西 )

    leny( 你的 )+ wawo(情况)= lewo( 你的情况 )

    liny( 他的 )+ vavo( 人 )= livo( 他的人 )

    qony(我眼的)+ vavo( 人 )= qovo( 我看见的人 )

    geny(你耳的)+ wawo(情况)= gewo(你听见的情况)

    hiny(他手的)+ lulv( 物 )= hilv(他拿着的东西)

    hony(我手的)+ wawo(情况)= howo(我在做的事情)

    deny(你脚的)+ lulv( 物 )= delv(你踩着的东西)

复数代词:用来指代群体的代词
结构:由代词复数变换(词尾加 r)而来
例如:lole(我) + r(复数变换)= loler(我们)//源代词
    leli(你) + r(复数变换)= lelir(你们)
    qiqu(他眼)+ r(复数变换)= qiqur(他们的眼)
    le(我) + r(复数变换)= ler(我们)//目标代词
    lu(他) + r(复数变换)= lur(他们)
    he(我的手)+ r(复数变换)= her(我们的手)
    la(那) + r(复数变换)= lar(那些)//远指代词
    lo(这) + r(复数变换)= lor(这些)//近指代词

疑问代词：用来指代不明确的人事物的代词

疑问代词:用来指代不明确的人事物的代词
    结构:由其他的代词疑问变换(重复首音节)而来
    例如:le_(疑问变换)+ leli(你)= leleli(哪个)
        li_(疑问变换)+ lilu(他)= lililu( 谁 )
        lu_(疑问变换)+ lulv(它)= lululv(什么)
        rv_(疑问变换)+ rvra(数)= rvrvra(多少)
        va_(疑问变换)+ vavo(人)= vavavo(何人)
        la_(疑问变换)+ la(那)= lala(哪里)
注意!疑问代词不分源代词和目标代词
注意!lole 也可以用疑问变换用来表示否定反问
例如:lolole ontato?
        我    会飞? (我怎么不知道)

单指代词:用来单独指代一人的代词
    结构:由其他的代词唯一变换(重复尾音节)而来
    例如:lole(我)+ _le(唯一变换)= lolele(我自己)
        leli(你)+ _li(唯一变换)= lelili(你自己)
        lilu(他)+ _lu(唯一变换)= lilulu(他自己)
        lulv(它)+ _lv(唯一变换)= lulvlv(它自己)
        vavo(人)+ _vo(唯一变换)= vavovo(一个人)

互指代词：用来指代关系双方的代词

<!-- Page 45 -->

合称代词:由两个代词和关系间缀 h 组成的合称代词

例如:lole(我)+ h(关系间缀:和)+ leli(你)= lohli(我和你)

    lole(我)+ h(关系间缀:和)+ lilu(他)= lohlu(我和他)

    leli(你)+ h(关系间缀:和)+ lilu(他)= lehlu(你和他)

    lilu(他)+ h(关系间缀:和)+ lilu(他)= lihlu(他和他)

注意!如果在组合时将低级的人称代词放在高级的人称代词前

    表示多个低级人称和一个高级人称组成的多人合称

例如:leli(你)+ h(关系间缀:和)+ lole(我)= lehle(你们和我)

    lilu(他)+ h(关系间缀:和)+ lole(我)= lihle(他们和我)

    lilu(他)+ h(关系间缀:和)+ leli(你)= lihli(他们和你)

注意!合指代词中间的关系间缀是可以省略的

例如:lole(我)+ leli(你)= loli(我你)

    leli(你)+ lilu(他)= lelu(你他)

    leli(你)+ lole(我)= lele(咱们)

任指代词:用来指代群体中的任意一个成员的代词

结构:由名词任一变换(前音节后加 r)而来

例如:vavo( 人 )+ _r_(任一变换)= varvo( 任何人 )

    lulv( 物 )+ _r_(任一变换)= lurlv(任何东西)

    wawo(情况)+ _r_(任一变换)= warwo(任何情况)

分指代词:用来分指群体中的所有成员的代词

结构:由直呼代词(指代对方的代词)任一变换而来

例如:leli(你)+ _r_(任一变换)= lerli(各位)

    lele(咱)+ _r_(任一变换)= lerle(大家)

遍指代词:用来遍指群体中的每一个成员的代词

结构:由名词或代词每一变换(前后音节都加 r)而来

例如:vavo( 人 )+ _r_r(每一变换)= varvor( 每个人 )

    lulv( 物 )+ _r_r(每一变换)= lurlvr(每件物品)

    wawo(情况)+ _r_r(每一变换)= warwor()

尊称代词:用来指代上级或长辈带有尊敬成分的代词

结构:由人称代词褒义变换(前音节后加 n)而来

例如:leli(你)+ _n_(褒义变换)= lenli(您)

注意!尊称代词不分源代词和目标代词

注意!尊称一般不用在 lole 上

    除非为了表现自己的傲慢

例如:lonle(老子我)

亲称代词:用来指代让人愉悦的人的带有愉悦成分的代词

结构:由人称代词愉悦变换(后音节后加 n)而来

例如:leli(你)+ _n(愉悦变换)= lelin(你:让人愉悦的你)

    lilu(他)+ _n(愉悦变换)= lilun(他:让人愉悦的他)

    li(你)+ _n(愉悦变换)= lin(你:让人愉悦的你)

    lu(他)+ _n(愉悦变换)= lun(他:让人愉悦的他)

注意!亲称可以和尊称叠加使用

    一般用于和蔼可亲的长辈或上级

例如:leli(你)+ _n_(褒义)+ _n(愉悦)= lenlin(您:亲切的您)

注意!亲称也可用在 lole 或 le 上

    用来表示微笑的我

例如:lolen(我:微笑的我)

注意!在 Laloxv 语中 lelin 也被当作问候语'你好'来用

例如:lelin vTangmu

    你好    汤姆

<!-- Page 46 -->

阴性代词:用来指代女性或美丽的事物的带有赞美成分的代词
结构:由名词或代词阴性变换(词尾加 m)而来
例如:leli(你)+ m(阴性变换)= lelim(妳)
    lilu(他)+ m(阴性变换)= lilum(她)
    li(你)+ m(阴性变换)= lim(妳)
    lu(他)+ m(阴性变换)= lum(她)
注意!阴性变换在和复数变换叠加使用时要放在复数变换之后
例如:lelirm(妳们)
    lilurm(她们)
    lirm(妳们)
    lurm(她们)
注意!lole或le不用加 m 自恋的不妨自加
    leli或li对高颜值女性才加 m 对于 lole自加 m的必须加
    lilu或 lu必须加 m 女汉子可以不加
    lulv或 lv漂亮完美的物品可以加 m

注解代词:后面带有注解说明的指示代词
结构:由指示代词动态变换(短元音换成长元音)而来
例如:la(那)% _aa(动态变换)= laa(那:后面带注解)
    lo(这)% _oo(动态变换)= loo(这:后面带注解)
注意!注解代词后面必须带有注解句节
例如:adalφy laa varvor ordalφy dado
    驶向    那    每个人    都驶向    地方
    \ 主句节 /  \指示代词注解句节/
例如:itatow loo tajor irtatow tato
    正飞在 这  云朵  正都飞在  天空
    \ 主句节 /  \指示代词注解句节/
补语用法:把注解指示代词放在名词后面当作补语来用的用法
例如:loy xyv laa utwfy safv
    这  鱼    那  跃出了  水面  (这条跃出水面的鱼)
对比用法:并列使用注解指示代词 loo和 laa来作优劣对比
例如:loo alay lXila laa eo'alay lXila
    这  去    希腊  好过  不去    希腊
例如:laa adalφy lXila loo  atalφy lXila
    那  乘车去  希腊  不如  乘飞机去  希腊

<!-- Page 47 -->

## 第 19 节 动词篇

Laloxv动词:Laloxv语没有专门的动词
    Laloxv语的所有动词都是由 动词头缀+ 其他词 转换而来//详见《动词头缀》
例如:a(动词头缀:要)+ tato(天空)= atato(要飞翔)可简写成 ata(要飞)
    o(动词头缀:将)+ dalφ( 车 )= odalφ(将上车)
及他动词:带有 及他语尾 或 及他语尾单用 的 Laloxv动词//详见《动词及他语尾》
例如:a(要)+ tato(天空)+ y(及他语尾:向)= atay(要飞向*某处*)
    o(将)+ dalφ( 车 )+ w(及他语尾:在)= odalφw(将行驶在*某地*)
注意!带 及他语尾单用(介词) 的 Laloxv动词也是及他动词
例如:ay(及他语尾单用:要向) *某处* atato(飞翔)
    ow(及他语尾单用:将在) *某地* odalφ(行驶)
趋向动词:在 Laloxv语中 趋向动词 的功能已被 及他动词 代替
存在动词:在 Laloxv语中 存在动词 的功能已被 及他动词 代替
情态动词:在 Laloxv语中 情态动词 已被取消
    因为动词头缀本身带有情态变换功能//详见《动词情态变换》
判断动词:在 Laloxv语中 判断动词'是'的功能已被 对应并列助词 代替//详见《并列助词篇》
动词的分类:根据被转换词的不同 Laloxv动词又可以被分成以下几类

环境动词:由 动词头缀+ 环境名 组成 用来描述在环境中的运动
例如:i(正)+ tato(天空)+ y(向)= itay(正飞向)
    o(将)+ dado(大地)+ y(向)= oday(将走向)
    a(要)+ saso( 水 )+ y(向)= asay(要游向)//用在不可能流动的事物时
    i(正)+ zazo( 影 )+ w(在)= izaw(正隐藏在)
    a(要)+ lalo(世界)+ y(向)= alay(要旅行至)
    a(要)+ lalo(世界)+ w(在)= alaw(要生活在)

现象动词:由 动词头缀+ 现象名 组成 用来描述现象本身的运动
例如:i(正)+ fafo( 风 )+ y(向)= ifay(正吹向)
    i(正)+ saso( 水 )+ y(向)= isay(正流向)//用在可流动的事物时
    o(将)+ qaqo( 光 )+ y(向)= oqay(将照亮)
    o(将)+ caco( 火 )+ w(在)= ocaw(将烧在)
    i(正)+ taso( 雨 )+ w(在)= itasow(正淋在)

工具动词:由 动词头缀+ 工具名 组成 用来描述使用工具的运动
例如:i(正)+ dalφ( 车 )+ y(向)= idalφy(正行驶至)
    i(正)+ salφ( 船 )+ y(向)= isalφy(正航行至)
    o(将)+ talφ(飞机)+ y(向)= italφy(将飞行至)
    o(将)+ rihφ(刷子)+ w(在)= orihφw(将擦刷在)
    i(正)+ bvgo(语言)+ w(在)= ibvgow(正描述在)

身体动词:由 动词头缀+ 身体名 组成 用来描述身体的运动
例如:i(正)+ lilu(身体)+ y(向)= iliy(正动作向)
    o(将)+ qoqe(眼睛)+ y(向)= oqoy(将看向)
    i(正)+ yofe(指肤)+ w(在)= iyofew(触摸在)
    o(将)+ xoxe(心脏)+ y(向)= oxoy(将牵挂向)
    i(正)+ tote( 头 )+ w(在)= itoy(正思考在)
    o(将)+ hohe( 手 )+ y(向)= ohoy(将拿向)

目的动词:由 动词头缀+ 目的名 组成 用来描述向目标运动
例如:a(要)+ dalφ( 车 )= adalφ(要上车)
    o(将)+ saso( 水 )= osaso(将下水)
    o(将)+ fφ(衣服)= ofφ(将穿衣)
    a(要)+ vφ(座位)= avφ(要坐下)
    o(将)+ nano( 土 )= onano(将掩埋)

疑问动词:由 动词头缀+ 疑问代词 组成 用来表示寻找
例如:a(要)+ lala(哪里)= alala(要哪里)
    o(将)+ lililu(谁)= olililu(将谁)
    i(正)+ lulu(什么)= ilulu(正什么)

<!-- Page 48 -->

状态动词:由 动词头缀+ 状态名 组成 用来描述状态的变化
例如:i(正)+ qaqo( 光 )= iqaqo(正发光)
    o(将)+ sajo(蒸汽)= osajo(将蒸发)
    i(正)+ sakv( 冰 )= isakv(正冻结)
    i(正)+ kukv(固体)= ikukv(正凝固)
    i(正)+ nakv(石头)= inakv(正石化)
    i(正)+ kaso(金水)= ikaso(正融化)
    i(正)+ jaso(露水)= ijaso(正凝结)

过程动词:由 动词头缀+ 过程名 组成 用来描述过程
例如:o(将)+ sawlo(洗澡)= osawlo(将洗澡)
    i(正)+ liwso(游泳)= iliwso(正游泳)
    i(正)+ saylo(淋水)= isaylo(正淋水)
    a(要)+ sawfφ(洗衣)= asawfφ(要洗衣)
    o(将)+ bvkgo(争论)= obvkgo(将争论)
    i(正)+ bvxgo(交流)= ibvxgo(正交流)

程度动词:由 动词头缀+ 程度名 组成 用来描述程度变化
例如:i(正)+ tai(高)= itai(正升高)
    o(将)+ dai(低)= odai(将降低)
    a(要)+ yai(远)= ayai(要远离)
    o(将)+ bai(深)= obai(将深入)
    a(要)+ nai(重)= anai(要加重)
    i(正)+ rai(多)= irai(正增加)

复合动词:由 动词头缀+ 动作名+ 目标名 组成
例如:a(要)+ zvza(关闭)+ saso(水)= azvso(要关水)
    o(将)+ kvka(静止)+ haho(电)= okvho(将停电)
    i(正)+ cucv(缺少)+ vavo(人)= icuvo(正缺人)

描述动词:由 动词头缀+ 多个及他语尾 组成
例如:i(正)+ tw(在上)+ sw(经过)= itwsw(正越过)
    o(将)+ tw(在上)+ dy(向下)= otwdy(将下落)
    a(要)+ ty(向上)+ dw(在下)= atydw(要跳跃)
    i(正)+ nw(在内)+ sw(经过)= inwsw(正通过)
    o(将)+ dy(向下)+ ty(向上)= odty(将反弹)

人称动词:由 动词头缀+ 人称代词 组成 用来表示驱使某人
例如:a(要)+ lilu(他)+ y(去)= aliluy(要他去*哪里做什么*)
    o(将)+ leli(你)+ w(在)= oleliw(将让你在*哪里做什么*)

拟音动词:由 动词头缀+ 纯拟音 组成 用来从其他语言中借动词
例如:o(将)+ &copi(英语 copy的拟音)= o&copi(将拷贝)

借动字动词:由 动词头缀+ 关联拟音借动字 组成 用来表示一些源于汉语的动词
例如:a(要)+ honr(借动字:手拿)+ yy(向)= ahonryy(要拿)
    i(正)+ logl(借动字:身跪)+ ww(在)= iloglww(正跪在)
注意!及他语尾'y''w'在借动字后要写成'yy'和'ww'样式

<!-- Page 49 -->

## 第 20 节 形容词篇

*ID> Laloxv@aliyun.com

Laloxv 形容词:在 Laloxv 语中形容词被看作是粘贴在名词上的附加信息标签

    Laloxv 语的形容词由其他词加各种静态标签尾转换而来

例如:ao(程度元音:红)+ qy(颜色描述标签尾)= aoqy(色彩形容词:红的    )

    ao(程度元音:二)+ ry(数量描述标签尾)= aory(数量形容词:两个    )

    iu(程度元音:很)+    y(通用描述标签尾)= iuy (程度形容词:很    )

    tiu(静形:很高) +    y(通用描述标签尾)= tiuy(高度形容词:很高的)

    lole(代词:我) + ny(归属描述标签尾)= lony(物主形容词:我的    )

静态标签尾:专门用于粘贴名词的含 y 标签尾 //详见《标签尾缀》

例如: _qy(颜色描述静态标签尾)

    _ny(归属描述静态标签尾)

    _ry(数量描述静态标签尾)

形容词的修饰:Laloxv 语允许在形容词前加一用于修饰的词根

    用来对形容词进行夸张或定向修饰

例如:tato(天空)+ laiy(大的)= talaiy(天空般广阔的)

    saso( 水 )+ saiy(软的)= sasaiy(水一般轻柔的)

    caco( 火 )+ aofy(热的)= caaofy(火一般炙热的)

    φaφo(时间)+ haiy(短的)= φahaiy( 短时间的    )

形容词转名词:将形容词的静态标签尾中的 y 替换为 e 就可将形容词变为名词

例如:aoqy(红色的)->替换 y 为 e= aoqe(名词:红色物)

    aory(两个的)->替换 y 为 e= aore(名词: 两物    )

    tiuy(很高的)->替换 y 为 e= tiue(名词: 很高物)

    saxy(随性的)->替换 y 为 e= saxe(名词:随性者)

注意!在 Laloxv 语中数量词被归为形容词叫数量形容词

例如:saogia(21)+ ry(数量标签尾)= saogiary(21个)

注意!在 Laloxv 语中物主代词被归为形容词叫物主形容词

例如:leli(你)+ ny(归属标签尾)= leny(你的)

    lilu(他)+ ny(归属标签尾)= liny(他的)

注意!通用静态标签尾'y'在关联拟音借动字后要写成'yy'形式

例如:honr(借动字:手拿)+ yy(通用尾)= honryy(可手拿的)

注意!如果需要从别的语言中借形容词

    可以使用 纯拟音+ 静态标签尾 的方式

例如:&humo(纯拟音:英语 humor)+ _py(男形尾)= &humopy(幽默的)

Laloxv 语常用形容词表：

通用形容词:由其他词+ 通用静态标签尾 转换而来

例如:ou(极)+ y(通用尾)= ouy(极度的)

    lai(大)+ y(通用尾)= laiy(大的)

    xai(小)+ y(通用尾)= xaiy(小的)

    tai(高)+ y(通用尾)= taiy(高的)

    tato(天)+ y(通用尾)= tay(天空的)

    fafo(风)+ y(通用尾)= fay(风的)

    tas(雨)+ y(通用尾)= tasoy(雨的)

    nvha(等距)+ y(通用尾)= nvhay(平行的)

    nvtv(等顶)+ y(通用尾)= nvtvy(水平的)

    tuya(顶向)+ y(通用尾)= tuyay(垂直的)

身态形容词:由其他词+ 身体状态描述标签尾 转换而来

例如:qai(明)+ ly(身态尾)= qaily(精力充沛的)

    zai(暗)+ ly(身态尾)= zaily(疲倦消沉的)

    gai(宽)+ ly(身态尾)= gaily(肥胖的)

    jai(窄)+ ly(身态尾)= jaily(消瘦的)

    lai(大)+ ly(身态尾)= laily(高大的)

    xai(小)+ ly(身态尾)= xaily(矮小的)

    vai(旧)+ ly(身态尾)= vaily(衰老的)

    pai(强)+ ly(身态尾)= paily(强壮的)

<!-- Page 50 -->

$$ \begin{array}{l}心情形容词:由其他词+心情描述静态标签尾 转换而来\\例如:eo(透)+xy(心情尾)=eoxy(心情失落的)\\\quad ia(白)+xy(心情尾)=iaxy(心情放松的)\\\quad ao(红)+xy(心情尾)=aoxy(心情激动的)\\\quad ei(橙)+xy(心情尾)=eixy(心情喜悦的)\\\quad ie(黄)+xy(心情尾)=iexy(心情愉悦的)\\\quad ai(绿)+xy(心情尾)=aixy(心情平和的)\\\quad iu(青)+xy(心情尾)=iuxy(心情忧伤的)\\\quad ui(蓝)+xy(心情尾)=uixy(心情悲伤的)\\\quad ou(紫)+xy(心情尾)=ouxy(心情紧张的)\\\quad ua(黑)+xy(心情尾)=uaxy(心情绝望的)\\\quad qai(明)+xy(心情尾)=qaixy(心情光亮的\\\quad zai(暗)+xy(心情尾)=zaixy(心情阴暗的\\\quad tai(高)+xy(心情尾)=taixy(心情高亢的\\\quad dai(低)+xy(心情尾)=daixy(心情低落的\\\quad caco(火)+xy(心情尾)=caxy(心情燃火的\\\quad saso(水)+xy(心情尾)=saxy(心情随水的\\ \end{array} $$

 $$ \begin{array}{l}结构形容词:由其他词+结构描述静态标签尾转换而来\\\quad例如:qai(明)+ty(结构尾)=qaity(清晰明确的)\\\quad rai(多)+ty(结构尾)=raity(复杂的)\\\quad xai(小)+ty(结构尾)=xaity(精密精确的)\\\quad gai(宽)+ty(结构尾)=gaity(冗余容错的)\\\quad tai(高)+ty(结构尾)=taity(先进高效的)\\\quad quqv(空)+ty(结构尾)=quty(空心的)\\\quad huhv(连)+ty(结构尾)=huty(连续的)\\ \end{array} $$

材质形容词：由其他词+ 材质描述静态标签尾 转换而来(也用来表示触感)

 $$ \begin{aligned}&\mathrm{mai(弱)+dy(材质尾)=maidy(易碎的)}\\&\mathrm{pai(强)+dy(材质尾)=paidy(结实的)}\\&\mathrm{lai(大)+dy(材质尾)=laidy(粗糙的)}\\&\mathrm{xai(小)+dy(材质尾)=xaidy(细质的)}\\&\mathrm{fafo(风)+dy(材质尾)=fady(轻柔的)}\\&\mathrm{qaqo(光)+dy(材质尾)=qady(光滑的)}\\&\mathrm{saso(水)+dy(材质尾)=sady(湿润的)}\\&\mathrm{nano(土)+dy(材质尾)=nady(磨沙的)}\\&\mathrm{fvso(油)+dy(材质尾)=fvsody(油腻的)}\end{aligned} $$

女性形容词：由其他词+ 女性描述静态标签尾 转换而来

 $$ ai(明)+my(女形尾)=qaimy(美丽的) $$

 $$ \mathrm{hai}(\text{近})+\mathrm{my}(\text{女形尾})=\mathrm{haimy}(\text{可爱的}) $$

 $$ \mathrm{qaqo}(\text{光})+\mathrm{my}(\text{女形尾})=\mathrm{qamy}(\text{活泼的}) $$

 $$ \mathrm{saso}(\text{水})+\mathrm{my}(\text{女形尾})=\mathrm{samy}(\text{柔弱的}) $$

 $$ \mathrm{caco(火)+my(女形尾)=camy(火爆的)} $$

 $$ \mathrm{raro}(\text{木})+\mathrm{my}(\text{女形尾})=\mathrm{ramy}(\text{迟钝的}) $$

 $$ \mathrm{nano}(\pm)+\mathrm{my}(\text{女形尾})=\mathrm{namy}(\text{朴素的}) $$

 $$ \mathrm{kako}(\text{金})+\mathrm{my}(\text{女形尾})=\mathrm{kamy}(\text{华丽的}) $$

<!-- Page 51 -->

$$ \begin{aligned}&男性形容词:由其他词+男性描述静态标签尾转换而\\&例如:eo(透)+py(男形尾)=eopy(空灵的)\\&\quad ia(白)+py(男形尾)=iapy(纯洁的)\\&\quad ao(红)+py(男形尾)=aopy(热情的)\\&\quad ei(橙)+py(男形尾)=eipy(幽默的)\\&\quad ie(黄)+py(男形尾)=iepy(温柔的)\\&\quad ai(绿)+py(男形尾)=aipy(朴实的)\\&\quad iu(青)+py(男形尾)=iupy(智慧的)\\&\quad ui(蓝)+py(男形尾)=uipy(优雅的)\\&\quad ou(紫)+py(男形尾)=oupy(神秘的)\\&\quad ua(黑)+py(男形尾)=uapy(酷酷的)\\&\quad qai(明)+py(男形尾)=qaipy(英俊的)\\&\quad hai(近)+py(男形尾)=haipy(亲切的)\\&\quad qaqo(光)+py(男形尾)=qapy(阳光的)\\&\quad saso(水)+py(男形尾)=sapy(软弱的)\\&\quad caco(火)+py(男形尾)=capy(火爆的)\\&\quad raro(木)+py(男形尾)=rapy(迟钝的)\\&\quad nano(土)+py(男形尾)=napy(朴素的)\\&\quad kako(金)+py(男形尾)=kapy(纨绔的)\end{aligned} $$

表情形容词：由其他词+ 表情描述静态标签尾 转换而来(也用来表示状态)

 $$ \mathrm{ia}(\text{白})+\mathrm{wy}(\text{表情尾})=\mathrm{iawy}(\text{震惊的}) $$

 $$ \mathrm{ao}(\text{红})+\mathrm{wy}(\text{表情尾})=\mathrm{aowy}(\text{生气的}) $$

 $$ ei(\text{橙})+wy(\text{表情尾})=eiwy(\text{开心的}) $$

 $$ \mathrm{ie}(\text{黄})+\mathrm{wy}(\text{表情尾})=\mathrm{iewy}(\text{微笑的}) $$

 $$ ai(绿)+wy(表情尾)=aiwy(嫌弃的) $$

 $$ \mathbf{i}u(\text{青})+\mathbf{w}y(\text{表情尾})=\mathbf{i}uwy(\text{厌恶的}) $$

 $$ ui(\text{蓝})+wy(\text{表情尾})=uiwy(\text{痛苦的}) $$

 $$ \mathrm{ou}(\text{紫})+\mathrm{wy}(\text{表情尾})=\mathrm{ouwy}(\text{恐惧的}) $$

 $$ ua(\text{黑})+wy(\text{表情尾})=uawy(\text{复杂的}) $$

 $$ \mathrm{fai}(\text{轻})+\mathrm{wy}(\text{表情尾})=\mathrm{faiwy}(\text{轻松的}) $$

 $$ \mathrm{nai}(\text{重})+\mathrm{wy}(\text{表情尾})=\mathrm{naiwy}(\text{紧张的}) $$

 $$ \mathrm{raro}(\text{木})+\mathrm{wy}(\text{表情尾})=\mathrm{rawy}(\text{呆滞的}) $$

 $$ \mathrm{saso}(\text{水})+\mathrm{wy}(\text{表情尾})=\mathrm{sawy}(\text{哭泣的}) $$

 $$ \mathrm{caco(火)+wy(表情尾)=cawy(羞愤的)} $$

 $$ \begin{aligned}&\mathrm{nano}(\text{土})+\mathrm{wy}(\text{表情尾})=\mathrm{nawy}(\text{难看的})\\&\mathrm{kako}(\text{金})+\mathrm{wy}(\text{表情尾})=\mathrm{kawy}(\text{坚毅的})\end{aligned} $$

评价形容词：由其他词+ 评价描述静态标签尾 转换而来

 $$ \mathrm{qai}(\text{明})+\mathrm{by}(\text{评价尾})=\mathrm{qaiby}(\text{公正的}) $$

 $$ \mathrm{zai}(\text{暗})+\mathrm{by}(\text{评价尾})=\mathrm{zaiby}(\text{卑鄙的}) $$

 $$ \mathrm{lai}(\mathrm{大})+\mathrm{by}(\mathrm{评价尾})=\mathrm{laiby}(\mathrm{伟大的}) $$

 $$ \mathrm{xai}(\text{小})+\mathrm{by}(\text{评价尾})=\mathrm{xaiby}(\text{平凡的}) $$

 $$ \mathrm{bai}(\text{深})+\mathrm{by}(\text{评价尾})=\mathrm{baiby}(\text{忠诚的}) $$

 $$ \mathrm{wai}(\text{浅})+\mathrm{by}(\text{评价尾})=\mathrm{waiby}(\text{易变的}) $$

 $$ \mathrm{hai}(\text{近})+\mathrm{by}(\text{评价尾})=\mathrm{haiby}(\text{方便的}) $$

 $$ \mathrm{fai}(\text{远})+\mathrm{by}(\text{评价尾})=\mathrm{yaiby}(\text{麻烦的}) $$

 $$ \mathrm{rai}(\mathrm{多})+\mathrm{by}(\mathrm{评价尾})=\mathrm{raiby}(\mathrm{丰富的}) $$

 $$ \mathrm{cai}(\text{少})+\mathrm{by}(\text{评价尾})=\mathrm{caiby}(\text{贫乏的}) $$

 $$ \mathrm{tai}(\text{高})+\mathrm{by}(\text{评价尾})=\mathrm{taiby}(\text{高级的}) $$

 $$ \mathbf{kvka}(\text{恒定})+\mathbf{by}(\text{评价尾})=\mathbf{kvby}(\text{可靠的}) $$

 $$ \mathrm{svsa}(\text{变化})+\mathrm{by}(\text{评价尾})=\mathrm{svby}(\text{可疑的}) $$

 $$ qvqa(\mathrm{开放})+\mathrm{by}(\mathrm{评价尾})=\mathrm{qvby}(\mathrm{开放的}) $$

 $$ \dot{z}vza(\text{关闭})+\dot{b}y(\text{评价尾})=\dot{z}vby(\text{保守的}) $$

 $$ \mathrm{gvga}(\text{模糊})+\mathrm{by}(\text{评价尾})=\mathrm{gvby}(\text{马虎的}) $$

 $$ \mathrm{jvja}(\text{精确})+\mathrm{by}(\text{评价尾})=\mathrm{jvby}(\text{认真的}) $$

 $$ \mathrm{nunv}(\text{内部})+\mathrm{by}(\text{评价尾})=\mathrm{nuby}(\text{面熟的}) $$

 $$ \mathrm{fufv}(\text{外部})+\mathrm{by}(\text{评价尾})=\mathrm{fuby}(\text{见外的}) $$

 $$ \mathrm{wuwv}(\text{正面})+\mathrm{by}(\text{评价尾})=\mathrm{wuby}(\text{正确的}) $$

 $$ \mathrm{bubv}(\text{反面})+\mathrm{by}(\text{评价尾})=\mathrm{buby}(\text{错误的}) $$

<!-- Page 52 -->

物主形容词:由其他词+ 归属描述静态标签尾 转换而来
例如:lole(我)+ ny(归属尾)= lony(我的)
    leli(你)+ ny(归属尾)= leny(你的)
    lilu(他)+ ny(归属尾)= liny(他的)
    eo(零)+ ny(归属尾)= eony(无主的)
    ia(一)+ ny(归属尾)= iany(私有的)
    lvla(整)+ ny(归属尾)= lvny(公共的)

温度形容词:由其他词+ 温度描述静态标签尾 转换而来(也用来表示态度)
例如:ia(白)+ fy(温度尾)= iafy(炙热)
    ao(红)+ fy(温度尾)= aofy(烫的)
    ei(橙)+ fy(温度尾)= eify(热的)
    ie(黄)+ fy(温度尾)= iefy(温的)
    ai(绿)+ fy(温度尾)= aify(常温的)
    iu(青)+ fy(温度尾)= iufy(凉的)
    ui(蓝)+ fy(温度尾)= uify(冷的)
    ou(紫)+ fy(温度尾)= oufy(冻的)
    ua(黑)+ fy(温度尾)= uafy(极冻)
    caco(火)+ fy(温度尾)= cafy(滚烫的)
    qaqo(光)+ fy(温度尾)= qafy(温暖的)
    fafo(风)+ fy(温度尾)= fafy(清凉的)
    saso(水)+ fy(温度尾)= safy(冰凉的)
    kako(金)+ fy(温度尾)= kafy(冰冷的)
    sakv(冰)+ fy(温度尾)= sakvfy(寒冷的)
    kvka(恒)+ fy(温度尾)= kvfy(恒温的)
    tai(高)+ fy(温度尾)= taify(热的)
    dai(低)+ fy(温度尾)= daify(冷的)
    fafo(风)+ ei(橙)+ fy(温度尾)= faeify(闷热的)
    saso(水)+ ei(橙)+ fy(温度尾)= saeify(湿热的)

关系形容词：由其他词+关系描述静态标签尾转换而来

例如:φai(新)+ hy(关系尾)= φaihy(陌生的)
    vai(旧)+ hy(关系尾)= vaihy(熟悉的)
    hai(近)+ hy(关系尾)= haihy(相关的)
    yai(远)+ hy(关系尾)= yaihy(无关的)
    qai(明)+ hy(关系尾)= qaihy(公开的)
    zai(暗)+ hy(关系尾)= zaihy(隐秘的)
    rai(多)+ hy(关系尾)= raihy(复杂的)
    cai(少)+ hy(关系尾)= caihy(单纯的)

味道形容词：由其他词+ 味道描述静态标签尾 转换而来(也用来表示感受)

例如:eo(透)+ sy(味道尾)= eosy(无味)
    ia(白)+ sy(味道尾)= iasy(咸的)
    ao(红)+ sy(味道尾)= aosy(辣的)
    ei(橙)+ sy(味道尾)= eisy(甜的)
    ie(黄)+ sy(味道尾)= iesy(鲜的)
    ai(绿)+ sy(味道尾)= aisy(淡的)
    iu(青)+ sy(味道尾)= iusy(酸的)
    ui(蓝)+ sy(味道尾)= uisy(苦的)
    ou(紫)+ sy(味道尾)= ousy(麻的)
    ua(黑)+ sy(味道尾)= uasy(涩的)
    tai(高)+ sy(味道尾)= taisy(美味)
    kako(金)+ sy(味道尾)= kasy(金属味)
    nano(土)+ sy(味道尾)= nasy(泥土味)
    ou(紫)+ ao(红)+ sy(味道尾)= ouaosy(麻辣味)
    iu(青)+ ei(橙)+ sy(味道尾)= iueisy(酸甜味)

<!-- Page 53 -->

$$ \begin{array}{l}价值形容词:由其他词+价值描述静态标签尾转换而来\\\quad例如:nai(重)+ky(价值尾)=naiky(昂贵的)\\\quad\quad\quad\quad fai(轻)+ky(价值尾)=faiky(便宜的)\\\quad\quad\quad\quad\quad gai(高)+ky(价值尾)=gaiky(高价的)\\\quad\quad\quad\quad\quad dai(低)+ky(价值尾)=daiky(低价的)\\\quad\quad\quad\quad\quad cai(少)+ky(价值尾)=caiky(珍稀的)\\\quad\quad\quad\quad\quad rai(多)+ky(价值尾)=raiky(普通的)\\\quad\quad\quad\quad\quad xaxo(生命)+ky(价值尾)=xaky(宝贵的)\\\quad\quad\quad\quad\quad nano(土)+ky(价值尾)=naky(廉价的)\\\quad\quad\quad\quad\quad tato(天空)+ky(价值尾)=taky(天价的)\\\quad\quad\quad\quad\quad eo(0)+ky(价值尾)=eoky(零价值的)\\\quad\quad\quad\quad\quad quqv(空)+ky(价值尾)=quky(无价的)\\ \end{array} $$

色彩形容词：由其他词+色彩描述静态标签尾 转换而来

形状形容词：由其他词+ 形状描述静态标签尾 转换而来

 $$ \mathrm{e}o(\theta)+\mathrm{zy}(\mathrm{形状尾})=\mathrm{e}ozy(\mathrm{圆边形的:圆的}) $$

 $$ \mathrm{ia}(1)+\mathrm{zy}(\text{形状尾})=\mathrm{iazy}(\text{一边形的:线的}) $$

 $$ \mathrm{ao}(2)+\mathrm{zy}(\text{形状尾})=\mathrm{aozy}(\text{两边形的:角的}) $$

 $$ ei(3)+\mathrm{zy}(\text{形状尾})=\mathrm{eizy}(\text{三边形的:三角形的}) $$

 $$ ie(4)+\mathrm{zy}(\text{形状尾})=\mathrm{iezy}(\text{四边形的:矩形的}) $$

 $$ \mathrm{ai}(5)+\mathrm{zy}(\text{形状尾})=\mathrm{aizy}(\text{五边形的}) $$

 $$ \mathrm{iu}(6)+\mathrm{zy}(\text{形状尾})=\mathrm{iuzy}(\text{六边形的}) $$

 $$ ui(7)+zy(\text{形状尾})=uizy(\text{七边形的}) $$

 $$ \mathrm{ou}(8)+\mathrm{zy}(\text{形状尾})=\mathrm{ouzy}(\text{八边形的}) $$

 $$ ua(9)+zy(\text{形状尾})=uazy(\text{多边形的}) $$

 $$ \mathrm{yayo}(\text{星})+\mathrm{zy}(\text{形状尾})=\mathrm{yazy}(\text{星形的}) $$

 $$ \mathrm{saso}(\text{水})+\mathrm{zy}(\text{形状尾})=\mathrm{sazy}(\text{水滴形的}) $$

 $$ \mathrm{caco}(\text{火})+\mathrm{zy}(\text{形状尾})=\mathrm{cazy}(\text{火焰形的}) $$

 $$ \mathrm{nano}(\pm)+\mathrm{zy}(\text{形状尾})=\mathrm{nazy}(\text{粉末形的}) $$

 $$ \mathrm{haho}(\text{电})+\mathrm{zy}(\text{形状尾})=\mathrm{hazy}(\text{闪电形的}) $$

 $$ \mathbf{x}\mathbf{i}\mathbf{x}\mathbf{u}(\text{心})+\mathbf{z}\mathbf{y}(\text{形状尾})=\mathbf{x}\mathbf{i}\mathbf{z}\mathbf{y}(\text{心形的}) $$

 $$ \mathrm{lqyo(球)+zy(形状尾)=lqyozy(球形的)} $$

 $$ 1zu(柱)+zy(形状尾)=1zuzy(圆柱形的) $$

 $$ \mathrm{lzui}(\text{锥})+\mathrm{zy}(\text{形状尾})=\mathrm{lzuizy}(\text{圆锥形的}) $$

 $$ d(\text{凸弧边})+ai(5)+zy(\text{形状尾})=daizy(\text{凸弧边五边形的:五瓣花形的}) $$

 $$ j(\mathrm{曲端边})+\mathrm{ei}(3)+\mathrm{zy}(\mathrm{形状尾})=\mathrm{jeizy}(\mathrm{曲端边三边形的:圆角三角形的}) $$

<!-- Page 54 -->

声情形容词:由其他词+ 音情描述静态标签尾 转换而来(也用来表示性格)
例如:rai(多)+ gy(声情尾)= raigy(喧闹的)//用于场景
    cai(少)+ gy(声情尾)= caigy(清静的)//用于场景
    tai(高)+ gy(声情尾)= taigy(高亢的)
    dai(低)+ gy(声情尾)= daigy(低沉的)
    qai(明)+ gy(声情尾)= qaigy(响亮的)
    zai(暗)+ gy(声情尾)= zaigy(沙哑的)
    lai(大)+ gy(声情尾)= laigy(宏大的)//专用于声音
    xai(小)+ gy(声情尾)= xaigy(细微的)//专用于声音
    jai(窄)+ gy(声情尾)= jaigy(尖细的)
    gai(宽)+ gy(声情尾)= gaigy(浑厚的)
    fai(轻)+ gy(声情尾)= faigy(轻盈的)
    nai(重)+ gy(声情尾)= naigy(厚重的)
    mai(弱)+ gy(声情尾)= maigy(微弱的)
    pai(强)+ gy(声情尾)= paigy(强劲的)

气味形容词：由其他词+ 气味描述静态标签尾 转换而来(也用来表示感觉)

 $$ \mathrm{zai(暗)+jy(气味尾)=zajy(压抑气的)} $$

 $$ \mathbf{q}\mathbf{a}\mathbf{i}(\text{明})+\mathbf{j}\mathbf{y}(\text{气味尾})=\mathbf{q}\mathbf{a}\mathbf{i}\mathbf{j}\mathbf{y}(\text{活跃气的}) $$

 $$ \mathrm{lai}(大)+\mathrm{jy}(气味尾)=\mathrm{laijy}(大气的) $$

 $$ xai(小)+jy(气味尾)=xaijy(小气的) $$

 $$ \mathrm{vai}(\text{旧})+\mathrm{jy}(\text{气味尾})=\mathrm{vai}\mathrm{jy}(\text{陈腐气的}) $$

 $$ \varphi\mathrm{ai}(\text{新})+\mathrm{jy}(\text{气味尾})=\varphi\mathrm{aijy}(\text{新鲜气的}) $$

 $$ \mathrm{tai}(\text{高})+\mathrm{jy}(\text{气味尾})=\mathrm{taijy}(\text{高级气的}) $$

 $$ \mathrm{dai}(\text{低})+\mathrm{jy}(\text{气味尾})=\mathrm{daijy}(\text{低级气的}) $$

 $$ \mathrm{rai}(多)+\mathrm{jy}(\text{气味尾})=\mathrm{raijy}(\text{混杂气的}) $$

 $$ \mathrm{nano}(\pm)+\mathrm{jy}(\text{气味尾})=\mathrm{najy}(\text{泥土气的}) $$

 $$ \mathrm{caco}(\text{火})+\mathrm{jy}(\text{气味尾})=\mathrm{cajy}(\text{硝烟气的}) $$

 $$ \mathrm{canco}(\text{火})+\mathrm{jy}(\text{气味尾})=\mathrm{canjy}(\text{焦香气的}) $$

 $$ qaqo(\text{光})+jy(\text{气味尾})=qajy(\text{希望气的}) $$

 $$ fvfa(异)+jy(气味尾)=fvjy(奇怪气的) $$

 $$ \mathrm{xiso}(\text{血})+\mathrm{jy}(\text{气味尾})=\mathrm{xisojy}(\text{血腥气的}) $$

 $$ \mathrm{fiso}(\text{汗})+\mathrm{jy}(\text{气味尾})=\mathrm{fiso}\mathrm{jy}(\text{汗臭气的}) $$

 $$ \mathrm{fino(垢)+jy(气味尾)=finojy(体臭气的)} $$

 $$ \mathrm{cano}(\text{烬})+\mathrm{jy}(\text{气味尾})=\mathrm{canojy}(\text{焦煳气的}) $$

 $$ cajo(烟)+jy(气味尾)=cajojy(呛烟气的) $$

 $$ \mathrm{rano}(\text{朽})+\mathrm{jy}(\text{气味尾})=\mathrm{ranojy}(\text{腐木气的:发霉气的}) $$

 $$ xyv(鱼)+jy(气味尾)=xyvjy(鱼腥气的) $$

 $$ \mathrm{xangxo}(\text{生物})+\mathrm{jy}(\text{气味尾})=\mathrm{xangjy}(\text{生臭气的}) $$

 $$ \mathrm{eo}(\text{透明})+\mathrm{jy}(\text{气味尾})=\mathrm{eojy}(\text{没有气味的}) $$

 $$ \mathrm{ia}(白)+\mathrm{jy}(气味尾)=\mathrm{iajy}(纯洁气的) $$

 $$ \mathrm{ao}(\text{红})+\mathrm{jy}(\text{气味尾})=\mathrm{aojy}(\text{热情气的}) $$

 $$ \mathrm{ei}(\text{橙})+\mathrm{jy}(\text{气味尾})=\mathrm{eijy}(\text{活力气的}) $$

缺陷形容词：由其他词+ 缺陷描述静态标签尾 转换而来

 $$ \mathrm{titu(头)+cy(缺陷尾)=ticy(脑残的)} $$

 $$ \mathrm{hihu}(\text{手})+\mathrm{cy}(\text{缺陷尾})=\mathrm{hicy}(\text{手残的}) $$

 $$ kiku(牙)+cy(缺陷尾)=kicy(缺牙巴的) $$

 $$ x\dot{x}u(\dot{心})+c\dot{y}(\dot{缺陷尾})=x\dot{y}c\dot{y}(\dot{缺心眼的}) $$

身份形容词：由其他词+ 身份描述静态标签尾 转换而来

 $$ \text{例如:}nai(\text{重})+\mathrm{vy}(\text{身份尾})=\mathrm{naivy}(\text{尊贵的}) $$

 $$ \mathrm{fai}(\text{轻})+\mathrm{vy}(\text{身份尾})=\mathrm{faivy}(\text{卑微的}) $$

 $$ \mathrm{tai}(\text{高})+\mathrm{vy}(\text{身份尾})=\mathrm{taivy}(\text{高贵的}) $$

 $$ \mathrm{dai(低)+vy(身份尾)=daivy(低贱的)} $$

 $$ \mathrm{rai}(多)+\mathrm{vy}(身份尾)=\mathrm{raivy}(富有的) $$

 $$ \mathrm{cai}(\text{少})+\mathrm{vy}(\text{身份尾})=\mathrm{caivy}(\text{贫穷的}) $$

 $$ \mathrm{qai}(\text{明})+\mathrm{vy}(\text{身份尾})=\mathrm{qaivy}(\text{有名的}) $$

<!-- Page 55 -->

数量形容词：由其他词+ 数量描述静态标签尾 转换而来

数量形 名称 1 角色 1 数量 1 数量 1 数量 1 数量 1 数量 1
例如:eo(0)+ ry(数量尾)= eory(零个)
    ia(1)+ ry(数量尾)= iary(一个)
    ao(2)+ ry(数量尾)= aory(两个)
    ei(3)+ ry(数量尾)= eiry(三个)
    ie(4)+ ry(数量尾)= iery(四个)
    ai(5)+ ry(数量尾)= airy(五个)
    iu(6)+ ry(数量尾)= iury(六个)
    ui(7)+ ry(数量尾)= uiry(七个)
    ou(8)+ ry(数量尾)= oury(八个)
    ua(9)+ ry(数量尾)= uary(九个)
    rai(多)+ ry(数量尾)= rairy(多个)
    tato( 天 )+ ry(数量尾)= tary(天量的)
    kvka(恒定)+ ry(数量尾)= kvry(无限的)
    quqv( 空 )+ ry(数量尾)= qury(无数的)
    s(十位)+ ao(2)+ ry(数量尾)= saory(二十个)
    b(百位)+ ai(5)+ ry(数量尾)= bairy(五百个)
    k(千位)+ ua(9)+ ry(数量尾)= kuary(九千个)
    b(百位)+ ia(1)+ gvga(模糊)= biagvry(一百多个)
    gvga(模糊)+ b(百位)+ ia(1)= gvbiary(近一百个)
    iu(6)+ k(千位)+ ai(5)+ ry(数量尾)= iukairy(五千零六个)
    lvla(整体)+ ry(数量尾)= lvry(全部的)
    xvxa(部分)+ ry(数量尾)= xvry(部分的)
    lai(大)+ ry(数量尾)= lairy(半数的)
    lou(极大)+ ry(数量尾)= loury(八成的)

时间形容词：由其他词+ 时点描述静态标签尾 转换而来

 $$ \mathrm{rai(多)+}\varphi\mathrm{y(时间尾)=}\mathrm{rai\varphi y(长期的)} $$

 $$ \mathrm{cai}(\text{少})+\varphi\mathrm{y}(\text{时间尾})=\mathrm{cai}\varphi\mathrm{y}(\text{短期的}) $$

 $$ \mathrm{hai}(\text{近})+\varphi\mathrm{y}(\text{时间尾})=\mathrm{hai}\varphi\mathrm{y}(\text{近期的}) $$

 $$ \mathrm{yai}(\text{远})+\varphi\mathrm{y}(\text{时间尾})=\mathrm{yai}\varphi\mathrm{y}(\text{古老的}) $$

 $$ \varphi\mathrm{ai}(\text{新})+\varphi\mathrm{y}(\text{时间尾})=\varphi\mathrm{ai}\varphi\mathrm{y}(\text{新型的}) $$

 $$ \mathbf{vai}(\text{旧})+\varphi\mathbf{y}(\text{时间尾})=\mathbf{vai}\varphi\mathbf{y}(\text{过时的}) $$

 $$ \mathbf{pai}(\text{强})+\varphi\mathbf{y}(\text{时间尾})=\mathbf{pai}\varphi\mathbf{y}(\text{高速的}) $$

 $$ \mathrm{mai}(\text{弱})+\varphi\mathrm{y}(\text{时间尾})=\mathrm{mai}\varphi\mathrm{y}(\text{低速的}) $$

 $$ \mathrm{wawo}(\text{现实})+\varphi\mathrm{y}(\text{时间尾})=\mathrm{wa\varphi y}(\text{即时的}) $$

 $$ \mathbf{babo}(\text{记忆})+\varphi\mathbf{y}(\text{时间尾})=\mathbf{ba}\varphi\mathbf{y}(\text{历史的}) $$

 $$ \mathrm{vuvv}(\text{位置})+\varphi\mathrm{y}(\text{时间尾})=\mathrm{vu}\varphi\mathrm{y}(\text{当下的}) $$

 $$ \mathbf{kvka}(\text{恒定})+\varphi\mathbf{y}(\text{时间尾})=\mathbf{kv}\varphi\mathbf{y}(\text{永恒的}) $$

 $$ \mathrm{svsa}(变化)+\varphi\mathrm{y}(时间尾)=\mathrm{sv}\varphi\mathrm{y}(临时的) $$

 $$ \mathrm{wuwv}(\text{正面})+\varphi\mathrm{y}(\text{时间尾})=\mathrm{wu}\varphi\mathrm{y}(\text{幸运的}) $$

 $$ \mathbf{bubv}(\text{反面})+\varphi\mathbf{y}(\text{时间尾})=\mathbf{bu}\varphi\mathbf{y}(\text{倒霉的}) $$

<!-- Page 56 -->

## 第 21 节 副词篇

!bug> Laloxv@aliyun.com

Laloxv 副词:在 Laloxv 语中副词被看作是粘贴在动词上的附加信息标签

    Laloxv 语的副词由其他词加各种动态标签尾转换而来

例如:huhv(连接)+ vw(位置尾)= huvw(挨个)

    kvka(恒定)+ tw(判断尾)= kvtw(毕竟)

    tai(高) + _w(通用尾)= taiw(高高地)

动态标签尾:专门用于粘贴动词的含 w 标签尾 //详见《标签尾缀》

例如: _xw(态度描述动态标签尾)

    _ɦw(时间描述动态标签尾)

    _bw(概率描述动态标签尾)

    _pw(力度描述动态标签尾)

注意!在 Laloxv 语中副词只能粘贴于动词不管其间夹杂了多少其他词

例如:huvw vavo ifuvf //副词 huvw 隔着名词 vavo 粘贴于动词 ifuvf

    挨个 人 出去(人挨个出去)

注意!在 Laloxv 语中副词不能用于修饰形容词

    因为 Laloxv 语的形容词自带用于修饰程度的程度元音

例如:touy(极高的)中的程度元音 ou 就是形容词自带的程度修饰成分

注意!Laloxv 的副词是不能像形容词那样转为名词的

注意!如果需要从其他语言中借副词

    可以使用 纯拟音+ 动态标签尾 的方式

例如:&kuik(英语 quick 的纯拟音)+ sw(变化尾)= &kuiksw(迅速地)

Laloxv 语常用副词表：

通用副词:由 其他词+ 通用动态标签尾 转换而来

例如:tai(高)+ _w(通用尾)= taiw(高高地)

    dai(低)+ _w(通用尾)= daiw(低低地)

    rai(多)+ _w(通用尾)= raiw(频频地)//常常地

    fai(轻)+ _w(通用尾)= faiw(轻轻地)

    nai(重)+ _w(通用尾)= naiw(重重地)

    yai(远)+ _w(通用尾)= yaiw(远远地)

    mai(弱)+ _w(通用尾)= maiw(慢慢地)//缓缓地

    pai(强)+ _w(通用尾)= paiw(快快地)

    bai(深)+ _w(通用尾)= baiw(深深地)

    wai(浅)+ _w(通用尾)= waiw(浅浅地)

    zai(暗)+ _w(通用尾)= zaiw(暗暗地)//偷偷地

    qai(明)+ _w(通用尾)= qaiw(明明地)

    lai(大)+ _w(通用尾)= laiw(大大地)

    xai(小)+ _w(通用尾)= xaiw(稍稍地)//略略地

    jai(窄)+ _w(通用尾)= jaiw(仅仅地)//单单地

    gai(宽)+ _w(通用尾)= gaiw(统统地)//通通地

    kai(硬)+ _w(通用尾)= kaiw(切切地)//万万地

    qai(新)+ _w(通用尾)= qaiw(早早地)

    vai(旧)+ _w(通用尾)= vaiw(迟迟地)

 $$ \varphi\alpha\varphi\mathrm{o}(\text{时间})+\underline{\mathrm{w}}(\text{通用尾})=\varphi\mathrm{aw}(\text{时时地}) $$

 $$ \mathrm{dado}(地)+w(通用尾)=\mathrm{daw}(处处地) $$

 $$ xaxo(\text{生命})+w(\text{通用尾})=xaw(\text{活活地}) $$

 $$ \mathbf{lva}(\text{整体})+\mathbf{w}(\text{通用尾})=\mathbf{lvw}(\text{整整地}) $$

 $$ \mathrm{gvga}(\text{模糊})+\mathrm{\_w}(\text{通用尾})=\mathrm{gvw}(\text{草草地}) $$

 $$ jvja(精确)+w(通用尾)=jvw(好好地) $$

 $$ \mathrm{rvra}(\text{数量})+\mathrm{w}(\text{通用尾})=\mathrm{rvw}(\text{足足地}) $$

 $$ vvva(结果)+w(通用尾)=vvw(往往地) $$

 $$ \mathbf{bubv}(\text{反面})+\mathbf{\Pi}_{w}(\text{通用尾})=\mathbf{buw}(\text{偏偏地}) $$

 $$ \mathrm{huhv}(\text{连接})+\mathrm{w}(\text{通用尾})=\mathrm{huw}(\text{连连地}) $$

 $$ \mathrm{rurv}(\text{重复})+\mathrm{w}(\text{通用尾})=\mathrm{ruw}(\text{屡屡地}) $$

 $$ \mathrm{quqv}(\text{空透})+\mathrm{\_w}(\text{通用尾})=\mathrm{quw}(\text{白白地}) $$

<!-- Page 57 -->

范围副词:由 其他词+ 范围描述动态标签尾 转换而来
例如:eo(零)+ lw(范围尾)= eolw(没)
    ia(一)+ lw(范围尾)= ialw(单)
    cai(少)+ lw(范围尾)= cailw(仅仅)
    jai(窄)+ lw(范围尾)= jailw(仅)
    rurv(群体)+ lw(范围尾)= rulw(都)
    lvla(整体)+ lw(范围尾)= lvlw(全)
    dvda(基本)+ lw(范围尾)= dvlw(只)
    tvta(共同)+ lw(范围尾)= tvlw(共)
    yuyv(分离)+ lw(范围尾)= yulw(各)
    mvma(认知)+ lw(范围尾)= mvlw(凡)
    rvra(数量)+ lw(范围尾)= rvlw(总共)
    babo(记忆)+ lw(范围尾)= balw(历来)
    svsa(过程)+ lw(范围尾)= svlw(始终)
    fufv(外部)+ lw(范围尾)= fulw(另外)

态度副词:由 其他词+ 态度描述动态标签尾 转换而来(也被用来表示情绪)
例如:eo(透)+ xw(态度尾)= eoxw(失落地)
    ia(白)+ xw(态度尾)= iaxw(放松地)
    ao(红)+ xw(态度尾)= aoxw(激动地)
    ei(橙)+ xw(态度尾)= eixw(喜悦地)
    ie(黄)+ xw(态度尾)= iexw(愉悦地)
    ai(绿)+ xw(态度尾)= aixw(平和地)
    iu(青)+ xw(态度尾)= iuxw(忧伤地)
    ui(蓝)+ xw(态度尾)= uixw(悲伤地)
    ou(紫)+ xw(态度尾)= ouxw(紧张地)
    ua(黑)+ xw(态度尾)= uaxw(绝望地)
    tai(高)+ xw(态度尾)= taixw(高亢地)
    dai(低)+ xw(态度尾)= daixw(低落地)
    qvqa(开放)+ xw(态度尾)= qvxw(索性)
    svsa(变化)+ xw(态度尾)= svxw(宁可)
    zazo(隐藏)+ xw(态度尾)= zaxw(暗自)

判断副词:由 其他词+ 判断描述动态标签尾 转换而来
例如:eo(零)+ tw(判断尾)= eotw(无)
    kvka(恒定)+ tw(判断尾)= kvtw(毕竟)
    dvda(基本)+ tw(判断尾)= dvtw(起码)
    quqv(源头)+ tw(判断尾)= qutw(本来)
    bubv(反面)+ tw(判断尾)= butw(不用)
    wuwv(正面)+ tw(判断尾)= wutw(当然)
    dudv(底部)+ tw(判断尾)= dutw(到底)
    quqv(空缺)+ tw(判断尾)= qutw(没有)

程度副词:由 其他词+ 程度描述动态标签尾 转换而来
例如:hai(近)+ dw(幅度尾)= haidw(几乎)
    fvfa(不同)+ dw(程度尾)= fvdw(格外)
    cucv(空缺)+ dw(程度尾)= cudw(难以)
    dudv(底部)+ dw(程度尾)= dudw(基本)
    tutv(顶部)+ dw(程度尾)= tudw(顶 )
    lvla(整体)+ dw(程度尾)= lvdw(截然)//全然
    kukv(固定)+ dw(程度尾)= kudw(绝对)
    fufv(外部)+ dw(程度尾)= fudw(甚至)

幅度副词:由 其他词+ 幅度描述动态标签尾 转换而来
例如:lai(大)+ mw(幅度尾)= laimw(大幅)
    xai(小)+ mw(幅度尾)= xaimw(微微)//稍稍 稍微
    cucv(空缺)+ mw(幅度尾)= cumw(差点)
    fufv(外部)+ mw(幅度尾)= fumw(过于)

<!-- Page 58 -->

力度副词:由 其他词+ 力度描述动态标签尾 转换而来
例如:eo(零)+ pw(力度尾)= eopw(无力)
    lai(大)+ pw(力度尾)= laipw(大力)
    lvla(整体)+ pw(力度尾)= lvpw(全力)
    huhv(连续)+ pw(力度尾)= hupw(努力)
    tutv(顶部)+ pw(力度尾)= tupw(奋力)//极力 竭力
    dudv(底部)+ pw(力度尾)= dupw(尽力)

方式副词:由 其他词+ 方式描述动态标签尾 转换而来
例如:eo(零)+ fw(方式尾)= eofw(凭空)
    ia(一)+ fw(方式尾)= iafw(唯有)
    lai(大)+ fw(方式尾)= laifw(大肆)
    kai(硬)+ fw(方式尾)= kaifw(断然)
    fai(轻)+ fw(方式尾)= faifw(轻易)
    haho( 闪 )+ fw(方式尾)= hafw(迅速)
    qvqa(开放)+ fw(方式尾)= qvfw(公开)
    zvza(封闭)+ fw(方式尾)= zvfw(秘密)
    rurv(重复)+ fw(方式尾)= rufw(重新)
    huhv(连续)+ fw(方式尾)= hufw(陆续)
    kvka(恒定)+ fw(方式尾)= kvfw(稳步)
    quqv(空透)+ fw(方式尾)= qufw( 白 )
    lilu(身体)+ fw(方式尾)= lifw(亲身)//亲自
    hihu( 手 )+ fw(方式尾)= hifw(亲手)
    qiqu( 眼 )+ fw(方式尾)= qifw(亲眼)
    gigu( 耳 )+ fw(方式尾)= gifw(亲耳)
    cicu( 口 )+ fw(方式尾)= cifw(亲口)
    bibu( 背 )+ fw(方式尾)= bifw(偷偷)
    hihu(手)+ bφ(记录)+ fw(方式尾)= hibφfw(亲笔)

任意副词：由 其他词+ 任意描述动态标签尾 转换而来

任意副词:由 其他词+ 任意描述动态标签尾 转换需求
例如:φαφo(时间)+ nw(任意尾)= φanw(随时)
    dado( 地 )+ nw(任意尾)= danw(随地)
    vuvv(位置)+ nw(任意尾)= vunw(随处)
    jvja(目标)+ nw(任意尾)= jvnw(随便)
    vvva(结果)+ nw(任意尾)= vvnw(偶然)
    xixu( 心 )+ nw(任意尾)= xinw(随意)//任意
    hihu( 手 )+ nw(任意尾)= hinw(随手)
    cicu( 口 )+ nw(任意尾)= cinw(随口)

指示副词:由 其他词+ 指示描述动态标签尾 转换而来
例如:φυφν(源头)+ yw(指示尾)= φuyw(从此)
φαφο(时间)+ yw(指示尾)= φayw(从来)//历来 一向 向来
φνφα(原因)+ yw(指示尾)= φvyw(因此)
jvja(目标)+ yw(指示尾)= jvyw(为此)
xaxo(生命)+ yw(指示尾)= xayw(生来)//活到今天
vuvv(位置)+ yw(指示尾)= vuyw(至此)

关系副词：由 其他词+ 关系描述动态标签尾 转换而来

<!-- Page 59 -->

变化副词:由 其他词+ 变化描述动态标签尾 转换而来
例如:pai(快)+ sw(变化尾)= paisw(飞速)//快速
    mai(慢)+ sw(变化尾)= maisw(渐渐)//渐
    haho( 闪 )+ sw(变化尾)= hasw(突然)
    bubv(反面)+ sw(变化尾)= busw(反而)//倒是 到 反倒
    fvfa(不同)+ sw(变化尾)= fvsw(横竖)

恒定副词:由 其他词+ 恒定描述动态标签尾 转换而来
例如:xaxo(生命)+ kw(恒定尾)= xakw(注定)
    φaφo(时间)+ kw(恒定尾)= φakw(早晚)//迟早
    jvja(目标)+ kw(恒定尾)= jvkw(必将)
    svsa(过程)+ kw(恒定尾)= svkw(必得)
    φvφa(结果)+ kw(恒定尾)= φvkw(必定)
    cvca(需求)+ kw(恒定尾)= cvkw(必须)
    xixu( 心 )+ kw(恒定尾)= xikw( 必 )
    wawo(情况)+ kw(恒定尾)= wakw(的确)//果然 果真

效果副词:由 其他词+ 效果描述动态标签尾 转换而来
例如:quqv(空透)+ qw(效果尾)= quqw(白白)
    haho( 闪 )+ qw(效果尾)= haqw(顿时)//登时
    kvka(恒定)+ qw(效果尾)= kvqw(依然)//依旧 仍然 仍旧 还
    vvva(结果)+ qw(效果尾)= vvqw(已经)
    rurv(重复)+ qw(效果尾)= ruqw(再次)//再度 再
    gvga(模糊)+ qw(效果尾)= gvqw(依稀)
    jvja(精确)+ qw(效果尾)= jvqw(清楚)
    fufv(外部)+ qw(效果尾)= fuqw(居然)
    bubv(反面)+ qw(效果尾)= buqw(竟然)

猜测副词:由 其他词+ 猜测描述动态标签尾 转换而来
例如:lai( 大 )+ zw(猜测尾)= laizw(多半)//说不定
    xai( 小 )+ zw(猜测尾)= xaizw(万一)
    gvga(模糊)+ zw(猜测尾)= gvzw(大概)//大约 大致 大体
    bubv(反面)+ zw(猜测尾)= buzw(别是)
    fufv(外部)+ zw(猜测尾)= fuzw(不料)
    yuyv(分支)+ zw(猜测尾)= yuzw(或许)
    kukv(固定)+ zw(猜测尾)= kuzw(肯定)
    fvfa(不同)+ zw(猜测尾)= fvzw(莫非)
    zazo( 影 )+ zw(猜测尾)= zazw(恐怕)//怕
    φvφa(结果)+ zw(猜测尾)= φvzw(势必)

位置副词:由 其他词+ 位置描述动态标签尾 转换而来
例如:ia(一)+ vw(位置尾)= iavw(首位)
    rai(多)+ vw(位置尾)= raivw(到处)
    hai(近)+ vw(位置尾)= haivw(就近)
    huhv(连接)+ vw(位置尾)= huvw(挨个)
    tvta(共同)+ vw(位置尾)= tvvw(并肩)
    rurv(群体)+ vw(位置尾)= ruvw(处处)
    φuφv(源头)+ vw(位置尾)= φuvw(从头)
    fvfa(不同)+ vw(位置尾)= fvvw(分别)//分头
    vuvv(位置)+ vw(位置尾)= vuvw(就地)
    jujv(中间)+ vw(位置尾)= juvw(从中)

发声副词:由 其他词+ 发声描述动态标签尾 转换而来
例如:eo(零)+ gw(发声尾)= eogw(无声)//默默
    lai(大)+ gw(发声尾)= laigw(大声)
    xai(小)+ gw(发声尾)= xaigw(小声)
    fai(轻)+ gw(发声尾)= faigw(轻声)
    tai(高)+ gw(发声尾)= taigw(高声)
    dai(低)+ gw(发声尾)= daigw(低声)
    kai(硬)+ gw(发声尾)= kaigw(厉声)
    sai(软)+ gw(发声尾)= saigw(柔声)

<!-- Page 60 -->

$$ 感觉副词:由~其他词+感觉描述动态标签尾~转换而来 $$

 $$ \mathrm{gva}(\mathrm{模糊})+\mathrm{jw}(\mathrm{感觉尾})=\mathrm{gvjw}(\mathrm{仿佛})//\mathrm{似乎} $$

 $$ j\mathrm{vja}(\text{精确})+\mathrm{jw}(\text{感觉尾})=\mathrm{jvjw}(\text{分明}) $$

 $$ nvna(相同)+jw(感觉尾)=nvjw(简直) $$

 $$ \mathrm{fvfa}(\text{不同})+\mathrm{jw}(\text{感觉尾})=\mathrm{fvjw}(\text{格外})//\text{分外} $$

 $$ \mathrm{haho}( 闪 )+j\mathrm{w}(\text{感觉尾})=\mathrm{hajw}(\text{忽然}) $$

频次副词：由 其他词+ 频次描述动态标签尾 转换而来

 $$ \mathrm{e~or~w(0)+rw(频次尾)=e~or~w(零次)} $$

 $$ ia(1)+rw(频次尾)=iarw(一次) $$

 $$ \mathrm{ao}(2)+\mathrm{rw}(\text{频次尾})=\mathrm{aorw}(\text{两次}) $$

 $$ \mathrm{ei}(3)+\mathrm{rw}(\text{频次尾})=\mathrm{eirw}(\text{三次}) $$

 $$ ie(4)+rw(频次尾)=ierw(四次) $$

 $$ ai(5)+rw(频次尾)=airw(五次) $$

 $$ \mathrm{i}u(6)+\mathrm{r}w(\text{频次尾})=\mathrm{i}\mathrm{ur}w(\text{六次}) $$

 $$ u_{i}(7)+r_{w}(频次尾)=u_{i}r_{w}(七次) $$

 $$ ou(8)+rw(频次尾)=ourw(八次) $$

 $$ ua(9)+rw(频次尾)=uarw(九次) $$

 $$ s(\text{十位})+ia(1)+rw(\text{频次尾})=si\operatorname{arw}(\text{十次}) $$

 $$ b(\text{百位})+ao(2)+rw(\text{频次尾})=baorw(\text{百次}) $$

 $$ \mathrm{vuvv}(位置)+e_{0}(0)+rw(频次尾)=vueorw(第零次) $$

 $$ \mathrm{vuvv}(\text{位置})+\mathrm{ia}(1)+\mathrm{rw}(\text{频次尾})=\mathrm{vuiarw}(\text{第一次}) $$

 $$ \mathrm{vuvv}(\text{位置})+\mathrm{ao}(2)+\mathrm{rw}(\text{频次尾})=\mathrm{vuaorw}(\text{第两次}) $$

 $$ \mathrm{vuvv}(\text{位置})+\mathrm{ei}(3)+\mathrm{rw}(\text{频次尾})=\mathrm{vueirw}(\text{第三次}) $$

 $$ \mathrm{vuvv}(\text{位置})+\mathrm{ie}(4)+\mathrm{rw}(\text{频次尾})=\mathrm{vuierw}(\text{第四次}) $$

 $$ \mathrm{vuvv}(位置)+\mathrm{ai}(5)+\mathrm{rw}(频次尾)=\mathrm{vuairw}(第五次) $$

 $$ \mathrm{vuvv}(位置)+\mathrm{iu}(6)+\mathrm{rw}(频次尾)=\mathrm{vuiurw}(第六次) $$

 $$ \mathrm{vuvv}(位置)+\mathrm{ui}(7)+\mathrm{rw}(频次尾)=\mathrm{vuuirw}(第七次) $$

 $$ \mathrm{vuvv}(\text{位置})+\mathrm{ou}(8)+\mathrm{rw}(\text{频次尾})=\mathrm{vuourw}(\text{第八次}) $$

 $$ \mathrm{vuvv}(\text{位置})+\mathrm{ua}(9)+\mathrm{rw}(\text{频次尾})=\mathrm{vuuarw}(\text{第九次}) $$

 $$ \mathrm{vuvv}(\text{位置})+\mathrm{s}(\text{十位})+\mathrm{ia}(1)+\mathrm{rw}(\text{频次尾})=\mathrm{vusiarw}(\text{第十次}) $$

 $$ \mathrm{vuvv}(\text{位置})+\mathrm{b}(\text{百位})+\mathrm{ao}(2)+\mathrm{rw}(\text{频次尾})=\mathrm{vubaorw}(\text{第百次}) $$

 $$ \mathrm{rai}(多)+\mathrm{rw}(频次尾)=\mathrm{rainw}(屡次)//\mathrm{频频} $$

 $$ \mathrm{rurv}(\text{重复})+\mathrm{rw}(\text{频次尾})=\mathrm{rurw}(\text{不断})//\text{反复} $$

 $$ \mathrm{huhv}(\text{连接})+\mathrm{rw}(\text{频次尾})=\mathrm{hurw}(\text{接连})/(\text{连~连~连~连续~一~连}) $$

 $$ \mathrm{dvda}(\text{基本})+\mathrm{rw}(\text{频次尾})=\mathrm{dvrw}(\text{每})/(\text{每每}) $$

 $$ \mathrm{vuvv}(位置)+rw(频次尾)=vurw(逐一) $$

 $$ \mathrm{da\varphi o(年)+rw(频次尾)=da\varphi orw(逐年)} $$

疑问副词：由 其他词+ 疑问描述动态标签尾 转换而来

 $$ \varphi\mathrm{v}\varphi\mathrm{a}(\mathrm{原因})+\mathrm{cw}(\mathrm{疑问尾})=\varphi\mathrm{vcw}(\mathrm{因何}) $$

 $$ j\mathrm{vja}(\text{目标})+\mathrm{cw}(\text{疑问尾})=\mathrm{jvcw}(\text{为何}) $$

 $$ \mathrm{gvga}(可能)+\mathrm{cw}(疑问尾)=\mathrm{gvcw}(是否) $$

 $$ \varphi\varphi O(\text{时间})+\mathrm{cw}(\text{疑问尾})=\varphi\mathrm{acw}(\text{何时}) $$

 $$ vuvv(位置)+cw(疑问尾)=vucw(何处) $$

 $$ \mathrm{kukv(固定)+cw(疑问尾)=kucw(何必)//何苦} $$

 $$ \mathrm{rvra(程度)+cw(疑问尾)=rvcw(何等)} $$

 $$ \mathrm{babo(记忆)+cw(疑问尾)=bacw(何曾)} $$

 $$ mvma(认知)+cw(疑问尾)=mvcw(何尝) $$

 $$ vvva(结果)+cw(疑问尾)=vvcw(究竟) $$

 $$ \mathrm{bubv}(\text{反面})+\mathrm{cw}(\text{疑问尾})=\mathrm{bucw}(\text{难道})//\text{岂} $$

概率副词：由 其他词+ 概率描述动态标签尾 转换而来

 $$ \mathrm{eobw(不会)}//\mathrm{不可能} $$

 $$ ia(-)+bw(概率尾)=iabw(万一) $$

 $$ \mathrm{rai}(多)+bw(概率尾)=raibw(经常) $$

 $$ \mathrm{cai}(\text{少})+\mathrm{bw}(\text{概率尾})=\mathrm{caibw}(\text{偶尔}) $$

 $$ \mathrm{haho}(\text{闪})+\mathrm{bw}(\text{概率尾})=\mathrm{habw}(\text{不时}) $$

<!-- Page 61 -->

第 21 节 副词篇

时间副词：由 其他词+ 时间描述动态标签尾 转换而来

 $$ 例如:eo(零)+\varphi w(时间尾)=eo\varphi w(从未) $$

 $$ \mathbf{ia(一)+}\varphi w(时间尾)=\mathbf{ia\varphi w(首先)} $$

 $$ \mathrm{hai}(\text{近})+\varphi\mathrm{w}(\text{时间尾})=\mathrm{hai}\varphi\mathrm{w}(\text{近来})//\text{新近~最近} $$

 $$ \mathrm{hua}(\text{最近})+\varphi\mathrm{w}(\text{时间尾})=\mathrm{hua}\varphi\mathrm{w}(\text{方才})//\text{刚刚} $$

 $$ \mathrm{nunv}(\text{内部})+\varphi w(\text{时间尾})=\mathrm{nu}\varphi w(\text{按期}) $$

 $$ \mathbf{kvka}(恒定)+\varphi w(时间尾)=\mathbf{kv\varphi w}(按时) $$

 $$ jvja(精确)+\varphi w(时间尾)=jv\varphi w(准时) $$

 $$ \mathbf{babo}(\text{记忆})+\varphi w(\text{时间尾})=\mathbf{ba}\varphi w(\text{曾经})//\text{曾} $$

 $$ \mathrm{wuwv}(\text{正面})+\varphi\mathrm{w}(\text{时间尾})=\mathrm{wupw}(\text{趁机})//\text{乘机} $$

 $$ \mathrm{cuv}(\text{空缺})+\varphi w(\text{时间尾})=\mathrm{cu}\varphi w(\text{赶紧}) $$

 $$ \mathrm{lva}(\text{整体})+\varphi w(\text{时间尾})=\mathrm{lv\varphi w}(\text{全时})//\text{一直} $$

 $$ \mathbf{x}\mathbf{v}\mathbf{x}\mathbf{a}(\text{部分})+\mathbf{\varphi}\mathbf{w}(\text{时间尾})=\mathbf{x}\mathbf{v}\mathbf{\varphi}\mathbf{w}(\text{有时}) $$

 $$ \mathrm{cuv}(\text{空缺})+\varphi w(\text{时间尾})=\mathrm{cu}\varphi w(\text{赶紧})//\text{尽快} $$

 $$ \mathrm{cvca}(需求)+\varphi w(时间尾)=\mathrm{cv}\varphi w(及时) $$

 $$ \mathrm{haho}(\text{闪})+\varphi w(\text{时间尾})=\mathrm{ha}\varphi w(\text{瞬间})//\text{霎时} $$

 $$ \mathrm{wawo}(\mathrm{现实})+\varphi\mathrm{w}(\mathrm{时间尾})=\mathrm{wa\varphi w}(\mathrm{立即})//\mathrm{立刻~马上~当即} $$

 $$ nvna(\mathrm{相同})+\varphi w(\mathrm{时间尾})=nv\varphi w(\mathrm{同时}) $$

 $$ vvva(\mathrm{结果})+\varphi w(\mathrm{时间尾})=vv\varphi w(\mathrm{最终})//\mathrm{终~终于} $$

 $$ \varphi u\varphi v(\text{源头})+\varphi w(\text{时间尾})=\varphi u\varphi w(\text{趁早}) $$

 $$ \mathbf{huhv}(\text{连接})+\varphi w(\text{时间尾})=\mathbf{hu}\varphi w(\text{连忙}) $$

 $$ \mathrm{vuvv}(位置)+\varphi w(时间尾)=\mathrm{vuvw}(暂时) $$

 $$ \mathrm{dudv}(\text{底部})+\_\varphi w(\text{时间尾})=\mathrm{du}\varphi w(\text{最后}) $$

 $$ \mathrm{svsa}(\text{变化})+\varphi\mathrm{w}(\text{时间尾})=\mathrm{sv}\varphi\mathrm{w}(\text{忽而})//\text{一时~一会} $$

 $$ \varphi\alpha\varphi\mathrm{o}(\text{时间})+\mathrm{lv}\varphi\mathrm{w}(\text{全时})=\varphi\alpha\mathrm{lv}\varphi\mathrm{w}(\text{永远}) $$

 $$ \mathrm{da\varphi o(年)+lv\varphi w(全时)=dalv\varphi w(常年)} $$

 $$ \mathrm{ta\varphi o(一天)+lv\varphi w(全时)=talv\varphi w(成天)//整天} $$

 $$ \mathrm{qa\varphi o(日)+lv\varphi w(全时)=qalv\varphi w(整日)} $$

 $$ \mathrm{za\varphi o(夜晚)+lv\varphi w(全时)=zalv\varphi w(彻夜)} $$

位置副词：由 其他词+ 位置描述动态标签尾 转换而来

 $$ \mathrm{ia(一)+vw(位置尾)=iavw(首位)} $$

 $$ \mathrm{rai}(多)+\mathrm{vw}(位置尾)=\mathrm{raivw}(到处) $$

 $$ \mathrm{hai}(\text{近})+\mathrm{vw}(\text{位置尾})=\mathrm{haivw}(\text{就近}) $$

 $$ \mathbf{huhv}(连接)+\mathbf{vw}(位置尾)=\mathbf{huvw}(挨个) $$

 $$ \mathrm{tvta}(共同)+\mathrm{vw}(位置尾)=\mathrm{tvvw}(并肩) $$

 $$ \mathrm{ruv}(\text{群体})+\mathrm{vw}(\text{位置尾})=\mathrm{ruvw}(\text{处处}) $$

 $$ \varphi\upsilon\varphi\nu(\text{源头})+\nu\mathrm{w}(\text{位置尾})=\varphi\upsilon\nu\mathrm{w}(\text{从头}) $$

 $$ \mathrm{fvfa}(不同)+\mathrm{vw}(位置尾)=\mathrm{fvvw}(分别)//分头 $$

 $$ \mathrm{vuvv}(\text{位置})+\mathrm{vw}(\text{位置尾})=\mathrm{vuvw}(\text{就地}) $$

 $$ \mathrm{jujv}(\text{中间})+\mathrm{vw}(\text{位置尾})=\mathrm{juvw}(\text{从中}) $$

<!-- Page 62 -->

第 22 节 介词篇

[?存疑: 原文插图/图像块，纯文本无法完整表示]

Laloxv 介词:在 Laloxv 语中介词被看作是动词的一部分
介词本身不表示动作却能给动词指出位置 方向 来源 目的等参数
所以把介词说成是动词的参数助词也不为过
构成:Laloxv 语中的介词是由动词头缀加上动词语尾或并列助词等虚词成分构成的虚动词
例如:a_(要)+ _w(及他语尾:在)= aw(介词:要在)
i_(正)+ _y(及他语尾:向)= iy(介词:正向)
o_(将)+ _pw(涉他语尾:被)= ipw(介词:将被)
φ_(曾)+ _py(涉他语尾:把)= φpy(介词:曾把)
a_(要)+ yt(并列助词:和)= ayt(介词:要与)
o_(将)+ yq(并列助词:像)= oyq(介词:将像)
注意!Laloxv 语的介词在使用中对于词位没有特别的要求
介词可以在动词的前方或后方甚至可以远离动词或粘贴在动词尾部
但是介词必须与它的主人动词使用相同的动词头缀以此显示它们之间的关联
例如:odalφ adalφ oy xBeijg aφw xSaghai//介词 oy 归属拥有相同头缀的动词 odalφ
将行驶 要上车 向 北京 由 上海 //介词 aφw 归属拥有相同头缀的动词 adalφ
介用动词:在 Laloxv 语中允许动词被当作介词使用这样的动词就叫介用动词
例如:a_(要)+ gago(声)+ _sy(涉他语尾:让)= agasy(要叫)
o_(将)+ hihu(手)+ _zy(涉他语尾:以)= ohizy(将拿)
动用介词:同样在没有主人动词的语句中介词升格成为动词
例如:qayrkui iy qayo //因为没有主人动词 iy 升格成动词
向日葵 向 太阳

及他语尾转成介词表：//仅列出动词头缀 a 开头的介词作代表

aw（要在）

ay（要向）

atw（要在...上）

aty（要向...上）

adw（要在...下）

ady（要向...下）

ayw（要在...前）

awy（要向...前:过）

abw（要在...后）

aby（要向...后:回）

anw（要在...内）

any（要向...内:入）

afw（要在...外）

afy（要向...外:出）

axw（要在...中）    //无空隙的内

axy（要向...中:迎）//正对着的向

alw（要在...周）

aly（要向...周:开）//向周围远离

ajw（要在...间）    //大空隙的内

ajy（要向...间:穿）

agw（要在...旁）

agy（要向...旁:让）

ahw（要在...接:挨）

ahy（要向...接:近）

<!-- Page 63 -->

第 22 节 介词篇

涉他语尾转成介词表：//仅列出动词头缀 o 开头的介词作代表

<table><tr><td>opw</td><td>(将被)</td></tr><tr><td>opy</td><td>(将把)</td></tr><tr><td>omw</td><td>(将对)</td></tr><tr><td>omy</td><td>(将使)</td></tr><tr><td>osw</td><td>(将经)</td></tr><tr><td>osy</td><td>(将让)</td></tr><tr><td>okw</td><td>(将据)</td></tr><tr><td>oky</td><td>(将按)</td></tr><tr><td>oqw</td><td>(将凭)</td></tr><tr><td>oqy</td><td>(将任)</td></tr><tr><td>ozw</td><td>(将于)</td></tr><tr><td>ozy</td><td>(将以)</td></tr><tr><td>orw</td><td>(将由)</td></tr><tr><td>ory</td><td>(将至)</td></tr><tr><td>ocw</td><td>(将为)</td></tr><tr><td>ocy</td><td>(将给)</td></tr><tr><td>oɕw</td><td>(将因)</td></tr><tr><td>oɕy</td><td>(将待)</td></tr><tr><td>ovw</td><td>(将从)</td></tr><tr><td>ovy</td><td>(将到)</td></tr></table>

并列助词转成介词表：//仅列出动词头缀 i 开头的介词作代表

iyt (正同)

iyq (正像)

iym (正比)

iyp (正较)

介用动词表：//仅列出动词头缀 o 开头的介词作代表

 $$ \mathrm{otusw}(\text{将报经})=\mathrm{o}_{(\text{将})}+\mathrm{tutv}(\text{高级})+\mathrm{sw}(\text{经})=\mathrm{otusw}(\text{将上经}) $$

 $$ \mathrm{oduky}(\mathrm{将本着})=\mathrm{o}_{(\mathrm{将})}+\mathrm{dudv}(\mathrm{基础})+\mathrm{ky}(\mathrm{按})=\mathrm{oduky}(\mathrm{将基按}) $$

 $$ ojvy(\text{将奔着})=o_{-}(\text{将})+j\nu ja(\text{目标})+\_y(\text{向})=ojvy(\text{将标向}) $$

 $$ \mathrm{ocuqw}(\text{将趁着})=\mathrm{o}_{(\text{将})}+\mathrm{cucv}(\text{空缺})+\mathrm{qw}(\text{凭})=\mathrm{ocuqw}(\text{将趁着}) $$

 $$ \mathrm{owoy}(\text{将朝着})=o_{-}(\text{将})+\mathrm{wowe}(\text{我脸})+y(\text{向})=\mathrm{owoy}(\text{将面向}) $$

 $$ \mathrm{ov\varphi zy(将乘)=o_{-}(将)+v\varphi(座位)+zy(以)=ov\varphi zy(将位以)} $$

 $$ \mathrm{o\phi u\phi w(将出于)=o_{(将)}+\phi u\phi v(源头)+_{\phi}w(因)=o\phi u\phi w(将源因)} $$

 $$ \begin{aligned}&\mathrm{o\phi avw(将打从)=o\_(将)+\phi\alpha\phi o(时间)+\_vw(从)=o\phi avw(将时从)}\\&\mathrm{ohycw(将代=o\_(将)+byba(间接)+\_cw(为)=ohycw(将间为)}\end{aligned} $$

 $$ \mathrm{o\varphi a\varphi y(将等到)=o_{(将)+}\varphi a\varphi o(时间)+\_\varphi y(待)=o\varphi a\varphi y(将时待)} $$

 $$ \mathrm{ohvmw}(\text{将对待})=\mathrm{o}_{(\text{将})}+\mathrm{hvha}(\text{关系})+\mathrm{mw}(\text{对})=\mathrm{ohvmw}(\text{将关对}) $$

 $$ \mathrm{ofvmw}(\text{将对照})=\mathrm{o}_{(\text{将})}+\mathrm{fvfa}(\text{不同})+\mathrm{mw}(\text{对})=\mathrm{ofvmw}(\text{将异对}) $$

 $$ \mathrm{odukw}(\text{将根据})=o_{-}(\text{将})+\mathrm{dudv}(\text{基础})+\_kw(\text{据})=\mathrm{odukw}(\text{将基据}) $$

 $$ \mathrm{ohvzw}(\text{将关于})=o_{-}(\text{将})+\mathrm{hvha}(\text{关系})+\mathrm{zw}(\text{于})=\mathrm{ohvzw}(\text{将关于}) $$

 $$ \mathrm{og\varphi py}(\mathrm{将管})=\mathrm{o}_{(\mathrm{将})}+\mathrm{g\varphi}(\mathrm{语言})+\mathrm{py}(\mathrm{把})=\mathrm{og\varphi py}(\mathrm{将语把}) $$

 $$ \mathrm{ojvyt}(\mathrm{将和})=\mathrm{o}_{(\mathrm{将})}+\mathrm{jvja}(\mathrm{目标})+\mathrm{yt}(\mathrm{同})=\mathrm{ojvyt}(\mathrm{将标同}) $$

 $$ \mathrm{oduzw}(\text{将基于})=\mathrm{o}_{(\text{将})}+\mathrm{dudv}(\text{基础})+\mathrm{zw}(\text{于})=\mathrm{oduzw}(\text{将基于}) $$

 $$ \mathrm{okvvy}(\text{将及至})=\mathrm{o}_{(\text{将})}+\mathrm{kvka}(\text{恒定})+\mathrm{vy}(\text{到})=\mathrm{okvvy}(\text{将恒到}) $$

 $$ \mathrm{owazw}(\text{将鉴于})=\mathrm{o}_{(\text{将})}+\mathrm{wawo}(\text{情况})+\mathrm{zw}(\text{于})=\mathrm{owazw}(\text{将况于}) $$

 $$ ojvpy(\mathrm{将将})=o_{-}(\mathrm{将})+jvja(\mathrm{目标})+\mathrm{py}(\mathrm{把})=\mathrm{ojvpy}(\mathrm{将标把}) $$

 $$ \mathrm{ogasy}(\text{将叫})=\mathrm{o}_{(\text{将})}+\mathrm{gago}(\text{声音})+\mathrm{_sy}(\text{让})=\mathrm{ogasy}(\text{将声让}) $$

 $$ \mathrm{ofvyp}(\text{将较之})=\mathrm{o}_{(\text{将})}+\mathrm{fvfa}(\text{不同})+\mathrm{yp}(\text{较})=\mathrm{ofvyp}(\text{将异较}) $$

 $$ \mathrm{oduqw}(\text{将借着})=\mathrm{o}_{(\text{将})}+\mathrm{dudv}(\text{基础})+\mathrm{qw}(\text{凭})=\mathrm{oduqw}(\text{将基凭}) $$

 $$ \mathrm{or~vqy}(\mathrm{将~尽~着~})=\mathrm{o}_{(\mathrm{将})}+\mathrm{rvra}(\mathrm{数量})+\mathrm{qy}(\mathrm{任})=\mathrm{or~vqy}(\mathrm{将~全~任}) $$

 $$ \mathrm{o\varphi asw(将经过)=o\_(将)+\varphi\varphi o(时间)+\_sw(经)=o\varphi asw(将时经)} $$

 $$ \mathrm{ohvsw}(\text{将经由})=o_{-}(\text{将})+\mathrm{hvha}(\text{关系})+\mathrm{sw}(\text{经})=\mathrm{ohvsw}(\text{将系经}) $$

<!-- Page 64 -->

第 22 节 介词篇

 $$ \mathrm{owamw}(\text{将就})=\mathrm{o}_{(\text{将})}+\mathrm{wawo}(\text{情况})+\mathrm{mw}(\text{对})=\mathrm{owamw}(\text{将况对}) $$

 $$ \mathrm{ohvvy}(\text{将距})=\mathrm{o}_{(\text{将})}+\mathrm{hvha}(\text{距离})+\mathrm{_vy}(\text{到})=\mathrm{ohvvy}(\text{将距到}) $$

 $$ \begin{aligned}&\mathrm{owavy}(\text{考虑到})=\mathrm{o\_(将)}+\mathrm{wawo}(\text{情况})+\mathrm{_vy}(\text{到})=\mathrm{owavy}(\text{将}~\text{况}~\text{到})\\&\mathrm{ojuqw}(\text{将靠})=\mathrm{o\_(将)}+\mathrm{jujv}(\text{主要})+\mathrm{_qw}(\text{凭})=\mathrm{ojuqw}(\text{将主凭})\end{aligned} $$

 $$ \begin{aligned}&\mathrm{opvqw}(\text{将靠着})=\mathrm{o}_{-}(\text{将})+\mathrm{pvpa}(\text{刀重})+\mathrm{_qw}(\text{凭})=\mathrm{opvqw}(\text{将刀凭})\\&\mathrm{ohvvw}(\text{将离})=\mathrm{o}_{-}(\text{将})+\mathrm{hvha}(\text{距离})+\mathrm{_vw}(\text{从})=\mathrm{ohvvw}(\text{将距从})\end{aligned} $$

 $$ \mathrm{omairw}(\text{将连})=\mathrm{o}_{(\text{将})}+\mathrm{m5}(\text{弱})+\mathrm{rw}(\text{以})=\mathrm{om5rw}(\text{将弱以}) $$

 $$ \mathrm{o\phi ahy(将临)=o_{-(将)+}\phi\alpha\phi o(时间)+\_hy(近)=o\phi ahy(将时近)} $$

 $$ \mathrm{osvmy}(\text{将令})=\mathrm{o}_{(\text{将})}+\mathrm{svsa}(\text{变化})+\mathrm{my}(\text{使})=\mathrm{osvmy}(\text{将变使}) $$

 $$ \begin{aligned}&\mathrm{og\phi mw(将论)}~\equiv~\mathrm{o\_(将)}+~\mathrm{g\phi(语言)}+~\mathrm{mw(对)}~\equiv~\mathrm{og\phi mw(将语对)}\\&\mathrm{og\alpha gw(将冒着)}~\equiv~\mathrm{o\_(将)}+~\mathrm{c\alpha\alpha g(危险)}+~\mathrm{gw(凭)}~\equiv~\mathrm{og\alpha gw(将危凭)}\end{aligned} $$

 $$ \mathrm{olixy}(\text{将面对})=\mathrm{o}_{(\text{将})}+\mathrm{lilu}(\text{身体})+\mathrm{xy}(\text{迎})=\mathrm{olixy}(\text{将身迎}) $$

 $$ \mathrm{olihy}(\text{将面临})=\mathrm{o}_{(\text{将})}+\mathrm{lilu}(\text{身体})+\mathrm{hy}(\text{近})=\mathrm{olihy}(\text{将身近}) $$

 $$ \mathrm{ofuqw}(\text{将凭借})=\mathrm{o}_{(\text{将})}+\mathrm{fufv}(\text{外部})+\mathrm{qw}(\text{凭})=\mathrm{ofuqw}(\text{将外凭}) $$

 $$ \mathrm{oqvqy}(\text{将任凭})=\mathrm{o}_{(\text{将})}+\mathrm{qvqa}(\text{开放})+\mathrm{qy}(\text{任})=\mathrm{oqvqy}(\text{将放任}) $$

 $$ \mathrm{orvzy}(\mathrm{将数})=\mathrm{o}_{(\mathrm{将})}+\mathrm{rvra}(\mathrm{数量})+\mathrm{zy}(\mathrm{以})=\mathrm{orvzy}(\mathrm{将数以}) $$

 $$ \mathrm{onvsw}(\text{将顺着})=o_{-}(\text{将})+\mathrm{nvna}(\text{相同})+\mathrm{sw}(\text{经})=\mathrm{onvsw}(\text{将同经}) $$

 $$ \mathrm{og\varphi vy(将说到)=o_{-(将)+g\varphi(语言)+_vy(到)=og\varphi vy(将语到)} $$

 $$ \mathrm{ovuyt}(\text{将随})=\mathrm{o}_{(\text{将})}+\mathrm{vuvv}(\text{位置})+\mathrm{yt}(\text{同})=\mathrm{ovuyt}(\text{将位同}) $$

 $$ \mathrm{osvyt}(\text{将随着})=\mathrm{o\_}(\text{将})+\mathrm{svsa}(\text{变化})+\mathrm{yt}(\text{同})=\mathrm{osvyt}(\text{将变同}) $$

 $$ \mathrm{oxicw}(\text{将替})=\mathrm{o}_{(\text{将})}+\mathrm{xixu}(\text{他心})+\mathrm{cw}(\text{为})=\mathrm{oxicw}(\text{将心为}) $$

 $$ \mathrm{osvy}(\text{将往})=\mathrm{o}_{(\text{将})}+\mathrm{svsa}(\text{变化})+\mathrm{y}(\text{向})=\mathrm{osvy}(\text{将变向}) $$

 $$ \mathrm{ojvpw}(\mathrm{为...所})=\mathrm{o\_}(\mathrm{将})+\mathrm{jvja}(\mathrm{目标})+\mathrm{_pw}(\mathrm{被})=\mathrm{ojvpw}(\mathrm{将标被}) $$

 $$ ojvcw(\text{ 将为了 })=o_{-}(\text{ 将 })+jvja(\text{ 目标 })+c_{w}(\text{ 为 })=ojvcw(\text{ 将标为 }) $$

 $$ \mathrm{og}\varphi\mathrm{y}(\text{将问})=\mathrm{o}_{(\text{将})}+\mathrm{g}\varphi(\text{语言})+\mathrm{y}(\text{向})=\mathrm{og}\varphi\mathrm{y}(\text{将语向}) $$

 $$ \mathrm{ozvzw}(\mathrm{将限于})=\mathrm{o}_{(\mathrm{将})}+\mathrm{zvza}(\mathrm{限制})+\mathrm{zy}(\mathrm{于})=\mathrm{ozvzy}(\mathrm{将限于}) $$

 $$ \mathrm{ofvym}(\text{将相对})=\mathrm{o}_{(\text{将})}+\mathrm{fvfa}(\text{不同})+\mathrm{ym}(\text{比})=\mathrm{ofvym}(\text{将异比}) $$

 $$ \mathrm{onvsw}(\text{将循着})=\mathrm{o}_{(\text{将})}+\mathrm{nvna}(\text{相同})+\mathrm{sw}(\text{经})=\mathrm{onvsw}(\text{将同经}) $$

 $$ \mathrm{ohugw}(\text{将沿})=\mathrm{o}_{(\text{将})}+\mathrm{huhv}(\text{连续})+\mathrm{gw}(\text{旁})=\mathrm{ohugw}(\text{将连旁}) $$

 $$ \mathrm{onvsw}(\text{将沿着})=o_{-}(\text{将})+\mathrm{gugv}(\text{旁边})+\mathrm{sw}(\text{经})=\mathrm{onvsw}(\text{将旁经}) $$

 $$ \mathrm{odukw}(\text{将依据})=\mathrm{o}_{(\text{将})}+\mathrm{dudv}(\text{基础})+\mathrm{kw}(\text{据})=\mathrm{odukw}(\text{将基据}) $$

 $$ \begin{aligned}&\mathrm{opvqw}(\text{将依仅})=\mathrm{o}_{-}(\text{将})+\mathrm{pvpa}(\text{力量})+\mathrm{qw}(\text{凭})=\mathrm{opvqw}(\text{将力凭})\\&\mathrm{obuky}(\text{将依差})=\mathrm{o}_{-}(\text{将})+\mathrm{huby}(\text{持续})+\mathrm{ky}(\text{按})=\mathrm{obuky}(\text{将持按})\end{aligned} $$

 $$ \mathrm{ohuky}(\text{将依着})=\mathrm{o}_{(\text{将})}+\mathrm{huhv}(\text{持续})+\mathrm{ky}(\text{按})=\mathrm{ohuky}(\text{将持按}) $$

 $$ ojvzy(\mathrm{将以})=o_{-}(\mathrm{将})+jvja(\mathrm{目标})+_{-zy}(\mathrm{以})=ojvzy(\mathrm{将标以}) $$

 $$ \mathrm{opvzy}(\mathrm{将用})=\mathrm{o}_{(\mathrm{将})}+\mathrm{pvpa}(\mathrm{力量})+\mathrm{zy}(\mathrm{以})=\mathrm{opvzy}(\mathrm{将力以}) $$

 $$ \begin{array}{l}\text{oyuzw(将由 ~ )= o_(将)+ yuyv(分支)+ _zw(于)= oxvzw(将分于)}\\\text{ooyzw(将由于 )= o_(将)+ oyoa(开端)+ zw(于)= ooyzw(将源于)}\end{array} $$

 $$ \mathrm{obvzw}(\text{将有关})=\mathrm{o}_{(\text{将})}+\mathrm{bvba}(\text{信息})+\mathrm{zw}(\text{于})=\mathrm{obvzw}(\text{将息于}) $$

 $$ \mathrm{opvqw}(\text{将仗着})=\mathrm{o}_{(\text{将})}+\mathrm{pvpa}(\text{力量})+\mathrm{qw}(\text{凭})=\mathrm{opvqw}(\text{将力凭}) $$

 $$ \mathrm{okvky}(\text{将照})=\mathrm{o}_{(\text{将})}+\mathrm{kvka}(\text{标准})+\mathrm{ky}(\text{按})=\mathrm{okvky}(\text{将标按}) $$

 $$ \mathrm{ohuky}(\text{将照着})=\mathrm{o}_{(\text{将})}+\mathrm{huhv}(\text{持续})+\mathrm{ky}(\text{按})=\mathrm{ohuky}(\text{将持按}) $$

 $$ \mathrm{oyvmy}(\text{将针对})=\mathrm{o}_{(\text{将})}+\mathrm{yvya}(\text{方向})+\mathrm{my}(\text{对})=\mathrm{oyvmy}(\text{将向对}) $$

 $$ \mathrm{o\varphi avy(将正当)=o\_(将)+\varphi\varphi o(时间)+\_vy(到)=o\varphi avy(将时到)} $$

 $$ \mathrm{oyumw}(\text{将至于})=\mathrm{o}_{(\text{将})}+\mathrm{yuyv}(\text{分支})+\mathrm{mw}(\text{对})=\mathrm{oyumw}(\text{将支对}) $$

 $$ \mathrm{ojvmw}(\text{将之于})=\mathrm{o}_{(\text{将})}+\mathrm{jvja}(\text{目标})+\mathrm{mw}(\text{对})=\mathrm{ojvmw}(\text{将标对}) $$

 $$ \mathrm{o\varphi vvw(将自从)=o\_(将)+}\varphi\mathrm{v\varphi a(开端)+}\mathrm{vw(从)=o\varphi vvw(将源从)} $$

 $$ \mathrm{olvky}(\mathrm{将遵照})=\mathrm{o\_(将)}+\mathrm{lvla}(\mathrm{整体})+\mathrm{ky}(\mathrm{按})=\mathrm{olvky}(\mathrm{将整按}) $$

 $$ \mathrm{ovazy}(\mathrm{将作为})=o_{-}(\mathrm{将})+\mathrm{vavo}(\mathrm{职业})+\mathrm{zy}(\mathrm{以})=\mathrm{ovazy}(\mathrm{将职以}) $$

<!-- Page 65 -->

## 第 23 节 连词篇

!bug> Laloxv@aliyun.com

Laloxv 连词:在 Laloxv 语中传统的连词被细分成三个不同的词类

分别是 语况标注词 并列助词 接续助词

语况标注词:用来标注一个句节为 假设 限定 因由 条件 等语况的标注词

例如:因为 假如 如果 无论 当 等就是语况标注词 //详见 标注词篇

并列助词:依附在句节或名词后 用来标注该句节或名词为并列元素的助词

例如:和 与 或 不如 何如 等就是并列助词 //详见 并列助词篇

接续助词:是在前后两个句节间建立诸如 转折 同时 因果 让步 等关系的助词

例如:所以 但是 却 可是 不料 而且 甚至 等就是接续助词 //详见 接续助词篇

与常用汉语连词对应的 Laloxv 语语况标注词：

除非(iav)

因为(aov)

只要(eiv)

纵然(iev)

当 (aiv)

虽然(iuv)

不只(uiv)

就是(ouv)

假如(uav)

如果(uav)

与常用汉语连词对应的 Laloxv 语并列助词：

和 (yt)

与 (yt)

或 (yj)

而 (yk)

不如 (ym)

与部分汉语连词对应的 Laloxv 语接续助词：

再说(ouai)

可是(iua)

不料(aia)

所以(aoou)

于是(ouou)

不然(iaou)

否则(iaua)

甚至(uiui)

何况(ouui)

而且(ieui)

因此(aoao)

因而(aoao)

以免(oueo)

哪怕(eieo)

<!-- Page 66 -->

## 第 24 节 并列助词篇

[?存疑: 原文插图/图像块，纯文本无法完整表示]

并列助词:依附在句节或名词后 用来标注该句节或名词为并列元素的助词
例如:vTangmu yt vJeri yt
    汤姆    和 杰瑞
注意!最后一个并列助词是可以省略掉的
例如:vTangmu yt vJeri
    汤姆    和 杰瑞
注意!在 Laloxv 语中判断动词'是'的功能是由 对应并列助词'yv'来实现的
例如:lilu yv vJeri yv
    他  是  杰瑞  哟
注意!并列助词在加动词头缀的情况下变为介词
例如:lole oyt  vMin  yt  adalφy xHubei
    我  将和  小明  一同  乘车去  湖北
例如:lole ayq  fafo  yq  atato
    我  要像    风  一样  飞翔

<table><tr><td colspan="2">常用并列助词表：</td></tr><tr><td>yt[多选并列:相当于...和...和...和...]</td><td>例如:lole yt vTangmu yv haivo yv</td></tr><tr><td colspan="2">我 和 汤姆 是 朋友 哟</td></tr><tr><td>yj[单选并列:相当于...或...或...或...]</td><td>例如:oley qoulo yj zoulo yj</td></tr><tr><td colspan="2">将选择 光明 或 黑暗</td></tr><tr><td>yq[比况并列:相当于...像...像...像...]</td><td>例如:fafo yq itaw tato yq</td></tr><tr><td colspan="2">风一样 飞翔在 天空</td></tr><tr><td>yk[对等并列:相当于...而...而...而...]</td><td>例如:efafo yk etaso yk</td></tr><tr><td colspan="2">风起 而 雨落</td></tr><tr><td>yd[含举并列:相当于...啦...啦...啦...]</td><td>例如:vMin yd vHui yd vLi yd uryaidφ</td></tr><tr><td colspan="2">小明 啦 小慧 啦 小丽 啦等 都去旅行了</td></tr><tr><td>yc[缺举并列:相当于...呀...呀...呀...]</td><td>例如:vJun yc vYa yc vHu yc earyaidφ</td></tr><tr><td colspan="2">小军 呀 小雅 呀 小虎 呀等 都没去旅行</td></tr><tr><td>yv[对应并列:相当于...是...是...是...]</td><td>例如:lole yv fafo yv taso yv</td></tr><tr><td colspan="2">我是 风 哟 雨 哟</td></tr><tr><td>yz[无关并列:相当于...不是...不是...]</td><td>例如:lole yz fafo yz taso yz</td></tr><tr><td colspan="2">我 不是 风 不是 雨</td></tr><tr><td>yx[肯定并列:相当于...也好...也好...]</td><td>例如:fafo yx taso yx irxoxen</td></tr><tr><td colspan="2">风 也好 雨 也好 我都感激</td></tr><tr><td>yb[否定并列:相当于...也罢...也罢...]</td><td>例如:caco yb haho yb angryofe</td></tr><tr><td colspan="2">火 也罢 电 也罢 我都怕</td></tr><tr><td>yh[依次并列:相当于...然后...然后...]</td><td>例如:vMin yh vHui yh uryai</td></tr><tr><td colspan="2">小明 然后 小慧 先后 都离开了</td></tr><tr><td>ys[交替并列:相当于...一会...一会...]</td><td>例如:caqo yv qai ys zai ys</td></tr><tr><td colspan="2">火光 是 亮 一会 暗 一会</td></tr><tr><td>yg[主次并列:相当于...以及...以及...]</td><td>例如:qayo yt zayo yg yayo yv talv yv</td></tr><tr><td colspan="2">太阳 和 月亮 以及 星星 是 天体 哟</td></tr><tr><td>yn[归属并列:相当于...of...of...of...]</td><td>例如:xGuiyag yn xGuizou yn lZonggo yn</td></tr><tr><td colspan="2">贵阳 of 贵州 of 中国</td></tr><tr><td>ym[比弱并列:相当于...不如...不如...]</td><td>例如:osay la ym otay la ym</td></tr><tr><td colspan="2">游向 那 不如 飞向 那</td></tr><tr><td>yp[比强并列:相当于...好过...好过...]</td><td>例如:otay la yp osay la yp</td></tr><tr><td colspan="2">飞向 那 好过 游向 那</td></tr></table>

<!-- Page 67 -->

## 第 25 节 接续助词篇

[?存疑: 原文插图/图像块，纯文本无法完整表示]

接续助词:是在前后两个句节间建立诸如 转折 同时 因果 让步 等关系的助词

结构:Laloxv语的接续助词由前后两个双元音单元组成

    前面一个双元音单元用于标注前句节

    后面一个双元音单元用于引出后句节

    通过不同的前后单元组合来实现 转折 同时 因果 等关系的描述

例如:aoou(所以)= ao_(因此)+ _ou(就)= aoou(因此就)

    uiui(甚至)= ui_(除此)+ _ui(还)= uiui(除此还)

    ouou(于是)= ou_(如此)+ _ou(就)= ouou(如此就)

    ieia(但是)= ie_(纵此)+ _ia(却)= ieia(纵此却)

    iua(可是)= iu_(虽此)+ _ia(却)= iua(虽此却)

    aia(不料)= ai_(之时)+ _ia(却)= aia(之时却)

注意!接续助词中的双元音有自己单独含义和程度元音没半毛钱关系

注意!ie_(纵此:纵然如此)用来表示在有利条件下的情况 与 iu_相对

注意!iu_(虽此:虽然如此)用来表示在不利条件下的情况 与 ie_相对

注意!_eo(别,免,略)的含义有三个

    1.别 :在意向动词前是别(不要)的意思

    例如:aoeo aqe (因此别看)

    2.免 :在预测动词前是免(避免)的意思

    例如:oueo oca (以免燃烧)

    3.略 :在其他情况下是略(忽略)的意思

    例如:eieo viu (哪怕很旧)

另外!Laloxv的接续助词也可放在句首当叹词来用 //详见《叹词篇》

例如:aia[哎呀:用于突发的意外的情况]

    aoou[啊呕:用于出现无法改变情况]

    ouie[呕耶:用于结果非常好的情况]

接续助词前单元含义表：

接续助词前单元含义表

eo_ (略此):无关因素

ia_ (非此):意外情况

ao_ (因此):诱发原因

ei_ (为此):预定目标

ie_ (纵此):有利条件

ai_ (之时):同一时间

iu_ (虽此):不利条件

ui_ (除此):排除对象

ou_ (如此):确认事实

ua_ (若此):假设发生

接续助词后单元含义表

_eo (别):别免忽略别

_ia (却):预料之外却

_ao (而):间接影响而

_ei (以):预期结果以

_ie (才):最高标准才

_ai (并):同时进行并

_iu (也):最低标准也

_ui (还):超出预期还

_ou (就):直接作用就

_ua (则):预料之中则

<!-- Page 68 -->

第 25 节 接续助词篇

与常用汉语连词对应的 Laloxv 语接续助词：
至于(oeai:略此并) 例如:新房子就盖了百间[略此 并]添置的电器就不可胜数了
况且(iuai:虽此并) 例如:上海那么大[虽此 并]你又没地址 怎么找?
进而(uaai:若此并) 例如:先提出计划[若此 并]落实实施措施
并且(ieai:纵此并) 例如:她被评为先进[纵此 并]出席了大会
再则(aoai:因此并) 例如:学习不刻苦[因此 并]方法也不对
加上(aoai:因此并) 例如:他不太用功[因此 并]基础也差 成绩老是上不去
加以(aoai:因此并) 例如:他本就聪明[因此 并]用功 所以进步很快
再说(ouai:如此并) 例如:已经来不及了[如此 并]他也不一定有时间
加之(ouai:如此并) 例如:天气闷热[如此 并]车声不断 简直无法休息
自然(ouai:如此并) 例如:你应该学习别人的优点[如此 并]别人也要学习你的长处
以至(eiai:为此并) 例如:他非常专心地写生[为此 并]刮起风也不理会
然而(ouia:如此却) 例如:他虽然失败多次[如此 却]并不灰心
可是(iuia:虽此却) 例如:大家虽然很累[虽此 却]都很愉快
但是(ieia:纵此却) 例如:他想睡一会[纵此 却]睡不着
不过(ieia:纵此却) 例如:精神还不错[纵此 却]胃口不大好
不料(aia:之时却) 例如:今天本想出门[之时 却]下起雨来了
只是(eoia:略此却) 例如:功能多质量好[略此 却]价格贵了点
所以(aoou:因此就) 例如:因为下雨[因此 就]没去跑步
从而(aoou:因此就) 例如:由于交通事业的发展[因此 就]为城乡交流提供了便利
于是(ouou:如此就) 例如:大家一鼓励[如此 就]我恢复了信心
不然(iaou:非此就) 例如:快走吧[非此 就]要迟到了
而后(ouua:如此则) 例如:确有把握[如此 则]动手
然后(ouua:如此则) 例如:先研究一下[如此 则]再作决定
致使(aoua:因此则) 例如:由于字迹不清[因此 则]信件无法投递
否则(iaua:非此则) 例如:必须把场地清理好[非此 则]无法施工
甚至(uiui:除此还) 例如:参加的人很多[除此 还]不少老人也来了
何况(ouui:如此还) 例如:原本山路就难行[如此 还]下着大雨
而且(ieui:纵此还) 例如:他不仅会开汽车[纵此 还]会修理
而况(iuui:虽此还) 例如:一天内完成有困难[虽此 还]他是新手
以便(ieeí:纵此以) 例如:请写清楚邮政编码[纵此 以]迅速投递
以致(iuou:虽此以) 例如:未充分调查研究[虽此 以]做出错误的结论
以期(ouei:如此以) 例如:再接再励[如此 以]全胜
因此(aoao:因此而) 例如:我和他认识多年[因此 而]很了解他的性格
因而(aoao:因此而) 例如:下游河道狭窄[因此 而]河水容易泛滥
以免(oueo:如此免) 例如:加强安全措施[如此 免]发生工伤事故
哪怕(eieo:如此略) 例如:衣服干净就行[如此 略]旧点

<!-- Page 69 -->

## 第 26 节 语气助词篇

*ID> Laloxv@aliyun.com

语气助词:是用来给言语添加确定性的特殊助词

结构:Laloxv语的语气助词由一个不发音的助词标记'w'加拟音音节组成

例如:w(助词标记)+ ya(拟音音节)= wya(强确认:呀)

    w(助词标记)+ ma(拟音音节)= wma(强询问:吗)

注意!不同于传统语言 在 Laloxv语中语气助词是按确定性的大小来划分的

例如:wma( 吗 )的确定性较小

    wba( 吧 )的确定性较大

    wsa(而已)的确定性很大

    wla( 啦 )的确定性最大

    wya( 呀 )的确定性由小转大

    wxi( 兮 )的确定性由大转小

    wze( 者 )的确定性清空为零

注意!根据语气助词所含元音的不同可分为

    强语气(含 a) 平语气(含 o) 弱语气(含 e) 抒情语气(含 i)

例如:wya(强确认) wyo(确认) wye(弱确认) wxi(惊叹)

注意!语气助词可以用来代替动词或名词作为副词或形容词的粘贴目标

    用以突显粘贴其上的副词或形容词的着重性

例如:tato uiqy   wyo

    天空 蓝色的 哟

注意!在 Laloxv语中将言语分为描述用语和交流用语两类

    而区分这两种话语的标准 就是看话语是否带有语气助词

描述用语:不带语气助词 不期待对方作出相应反馈的话语

例如:vTagmu   adalφ

    汤姆    要上车    //描述 汤姆 要做什么

交流用语:带有语气助词 期待对方作出相应反馈的言语

例如:vTagmu   adalφ  wyo

    汤姆    要上车 哟 //叮嘱 汤姆 去做什么

注意!在 Laloxv语中允许同时使用两个语气助词叫语气助词连用

注意!语气助词连用的两个语气助词可以写成一个语气助词叫连用语气助词

例如:wle(弱确定)+ wma(强疑问)= wlema(了吗)

    wle(弱确定)+ wba(强推断)= wleba(了吧)

    wle(弱确定)+ wya(强确认)= wleya(了呀)

注意!如果需要从其他语言中借语气助词的话可以用助词标记'w'加拟音的方式

例如:w(助词标记)+ simida(韩语思密达的拟音)= wsimida

最后:关于强弱语气如何使用的问题:没什么规则 随意 随心 不会就使用一般语气

常用 Laloxv 语气助词表：

确定性较小语气助词：用于修饰言语的确定性较小的语气助词

单词表：wma(强疑问) wmo(疑问) wme(弱疑问)

用于疑问：你十二点之前能到吗(wma)

用于否定性反问：努力学习你的成绩会很差吗(wma)

用于小概率推测：该不会是某个名人嘛(wma)

用于随意性强调：人嘛(wma) 总会有些缺点的

确定性较大语气助词：用于修饰言语的确定性较大的语气助词

单词表：wba(强推断) wbo(推断) wbe(弱推断)

用于大概率推断：明年生意会好起来吧(wba)

用于建议：再试试看吧(wba)

用于商量：我唱歌可以吧(wba)

确定性很大语气助词：用于修饰言语的确定性很大的语气助词

单词表：wsa(强断定) wso(断定) wse(弱断定)

用于断定：没事的 一切都会好起来 萨(wsa)

用于限止：没什么 经常练习手顺而已(wsa)

<!-- Page 70 -->

第 26 节 语气助词篇

确定性最大语气助词:用于修饰言语的确定性最大的语气助词

    单词表:wla(强确定) wlo(确定) wle(弱确定)

    用于确定:没有时间 啦(wla)

    用于着重:他可就惨 啦(wla)

    用于已然:车已经开走了(wla)

    用于将然:将要迟到了(wla)

    用于定论:此三者 其美德 已(wla)

用于确定性询问:小李 呢(wle)

用于确定性反问:我怎么就不知道 呢(wle)

确定性转大语气助词:用于修饰言语的确定性由小转大的语气助词

    单词表:wya(强确认) wyo(确认) wye(弱确认)

    用于确认:若潜师而来 国可得 也(wye)

用于确认性感叹:真美 呀(wya)

    用于祈使:把门打开 哟(wyo)

    用于认同:董狐 古之良使 也(wye)

用于确认性询问:此谁 也(wye)

用于确认性强调:鸟之将死 其鸣 也(wye) 哀

确定性转小语气助词:用于修饰言语的确定性由大转小的语气助词

    使用场景:多用于当下确定但结果或发展走向不确定或不可控的情况

    单词表:wxi(惊叹)

    用于惊叹:力拔山河 兮(wxi) 气盖世

    用于担忧:民离散而相失 兮(wxi) 方仲春而东迁

    用于无奈:吁嗟默默 兮(wxi) 谁知吾之廉贞

    用于突发:大风起 兮(wxi) 云飞扬

确定性清空语气助词:用于修饰言语的确定性变为零的语气助词

    单词表:wze(者)

    用于说明:廉颇 者(wze) 赵之良将也

    用于解释:吾妻之美我 者(wze) 私我也

    用于定义:天下 者(wze) 高祖天下

    用于忽略:见其可欲也 则不顾其可恶也 者(wze)

<!-- Page 71 -->

## 第 27 节 称谓助词篇

[?存疑: 原文插图/图像块，纯文本无法完整表示]

所谓助词:置于人名或称谓名词后用于添加 亲切 尊敬 等语气成分的助词
结构:Laloxv语的称谓助词由一个不发声的助词标记'w'加拟音简写组成
例如:w(助词标记)+ s( saa的简写)= ws ( saa:相当于日语 sang)
    w(助词标记)+ sn(sana的简写)= wsn(sana:大人)
注意!Laloxv语的称谓助词的元音都是 aa 所以书写时省略掉元音
例如:ws(saa: 亲 )
    wj(jaa:小孩)
    wt(taa:前辈)
注意!Laloxv语的称谓助词可以添加身份尊敬成分'n'
例如:ws(saa)+ _n_= wsn(sana:大人)
    wj(jaa)+ _n_= wjn(jana:小殿下)
注意!Laloxv语的称谓助词可以添加职业尊敬成分'l'
例如:ws(saa)+ _t_= wsl(sala:大师)
注意!Laloxv语的称谓助词可以紧贴在人名或称谓名词后
例如:mamo(妈妈)+ _ws= maws(masaa:直呼妈妈)
    papo(爸爸)+ _ws= paws(pasaa:直呼爸爸)
    vKin( 金 )+ wsl= vKinwsl(kinsala:金大师)

<!-- Page 72 -->

## 第 28 节 叹词篇

*ID> Laloxv@aliyun.com

Laloxv 叹词：在 Laloxv 语中叹词实际上是接续助词的一个变种

如果说接续助词是在前后句节之间起接续作用的话

那么叹词就是在现实情况与语言之间起接续作用的接续助词

所以同一个接续助词放在两个句节之间是接续助词而放在句首则是叹词

例如:aia!! ukvso

哎呀！！ 停水了

对比:isawle  aia  ukvso

正洗澡 之时却 停水了

部分常用叹词：

iaia[呀呀:用于 左右为难 的情况]

aoie[奥耶:用于出现好转机的情况]

aoiu[奥唷:用于出现坏转机的情况]

aoou[啊呕:用于出现无法改变情况]

eia[ 误呀 ：用于 顾此失彼 的情况 ]

eiiu[ 诶唷 ：用于遭遇困难的情况 ]

ieou[ 呦 ：用于 不过如此 的情况]

aia[哎呀:用于突发的意外的情况]

aiiu[哎唷:用于突发的糟糕的情况]

uiiu[喂唷:用于糟糕程度超标情况]

ouia[呕呀:用于结果出乎预料情况]

ouie[呕耶：用于结果非常好的情况]

ouiu[呕唷:用于结果很糟糕的情况]

ouou[呕呕:用于结果很无奈的情况]

<!-- Page 73 -->

## 第 29 节 冠词篇

Laloxv 冠词:在 Laloxv 语中冠词被称为标注词
引用标注词 lav:读[laü]用于标注一个词为引用(从上下文,环境,知识背景等中引用)
相当于英语中的定冠词 the
例如:lav nakv (标注名词 nakv 为一个引用:这"石头")
注意!lav 也可以用来标注一个动词为引用代词
例如:lav itato(标注动词 itato 为一个引用:这"飞的")
注意!lav 也可以用来标注一个数词为引用代词
例如:lav ao (标注程度元音 ao 为一个引用:这"两个")
实例标注词 lve:读[lüe]用于标注一个词为实例
相当于英语中的不定冠词 a
例如:lve nakv (标注名词 nakv 为一个实例:一块石头)
注意!一个实例和一个是不同的
一个实例是具有普遍性代表性的一个

引用标注词 lav 的使用情景:
一.用于引用上文中提及或与上文相关联的事物
二.用于引用当前环境中或特定环境中的事物
三.用于引用下文的话题中心或重点
四.用于引用众所周知的事物
五.用于引用第三人(非交谈双方)的名字或职称
六.用于引用动词为代词
七.用于引用数词为代词
八.用于引用名词为代词

实例标注词 lve 的使用情景:
一.用于实例一个名词
二.用于实例一个动词为名词

<!-- Page 74 -->

## 第 30 节 量词篇

Laloxv 量词: 在 Laloxv 语中量词是 实例标注词(不定冠词)的一个带形与类的变种

结构：由表示形的辅音字母和表示类的元音字母加实例标注词 lve 组成

例如:l(形:大)+ e(类:动物)+ lve(实例标注词)= lelve(一头)
    d(形:矮)+ i(类:植物)+ lve(实例标注词)= dilve(一株)

量词一般使用：量词一般配合数量形容词一起使用

例如:aory lelve xniu

两 头 牛

量词单独使用:量词也可以单独当作 实例标注词(不定冠词)使用
例如:lelve xniu
    一头 牛
量词缺损使用:量词也可以在有数量形容词的情况下缺损使用
例如:aory xniu
    两 牛
注意!Laloxv 语是一种量词和复数变换共用的语言
    有量词的情况下可以不用复数变换也可以用
注意!Laloxv 量词也可以由单位缩写加实例标注词组成
例如:KG(千克)+ lve(实例标注词)= KGlve(一千克)
    M(米)+ lve(实例标注词)= Mlve(一米)
注意!在描述 vavo(人)时是不需要使用量词的
    直接使用数量形容词或标准实例标注词就可以了
例如:eiry vavo
    三 人
例如:lve vavo
    一个 人

量词的类：

 $$ \mathbf{A}(\text{范围})\quad\text{例如:}\mathrm{jalve}(\text{道})=\mathrm{j}(\text{窄})+\mathrm{a}(\text{范围})+\mathrm{lve}(\text{实例标注词})=\mathrm{jalve}(\text{窄范围实例标注词}) $$

 $$ \mathrm{o}(\text{物体})~\text{例如:}k\mathrm{olve}(\text{块})=\mathrm{k}(\text{硬})+\mathrm{o}(\text{物体})+\mathrm{lve}(\text{实例标注词})=\mathrm{k}olve(\text{硬物体实例标注词}) $$

 $$ \mathrm{E}(\mathrm{动物})~\mathrm{例如}:\mathrm{yelve}(\mathrm{条})=\mathrm{y}(\mathrm{长})+\mathrm{e}(\mathrm{动物})+\mathrm{lve}(\mathrm{实例标注词})=\mathrm{yelve}(\mathrm{长动物实例标注词}) $$

 $$ \mathrm{I}(\mathrm{植物})~\mathrm{例如}:\mathrm{tilve}(\mathrm{棵})=\mathrm{t}(\mathrm{高})+\mathrm{i}(\mathrm{植物})+\mathrm{lve}(\mathrm{实例标注词})=\mathrm{tilve}(\mathrm{高植物实例标注词}) $$

 $$ \mathrm{u}(\mathrm{容器})~\mathrm{例如}:x\mathrm{ulve}(\mathrm{瓶})=\mathrm{x}(\mathrm{小})+\mathrm{u}(\mathrm{容器})+\mathrm{lve}(\mathrm{实例标注词})=\mathrm{xulve}(\mathrm{小容器实例标注词}) $$

 $$ \mathrm{v}(\text{结构})~\text{例如:}~\mathrm{yvlve}(\text{艘})=\mathrm{y}(\text{长})+\mathrm{v}(\text{结构})+\mathrm{lve}(\text{实例标注词})=\mathrm{yvlve}(\text{长结构实例标注词}) $$

量词的形：

 $$ L(\mathrm{大})~例如:le\mathrm{lve}(\mathrm{头})=l(\mathrm{大})+\mathrm{e}(\mathrm{动物})+\mathrm{lve}(\mathrm{实例标注词})=\mathrm{le\mathrm{lve}}(\mathrm{大动物实例标注词}) $$

 $$ \mathrm{x(小)~例如:x\mathrm{ilve(粒)=x(小)+i(植物)+lve(实例标注词)=x\mathrm{ilve(小植物实例标注词)}}} $$

 $$ \mathrm{T}(\text{高})~\text{例如:}\mathrm{tvlve}(\text{栋})=\mathrm{t}(\text{高})+\mathrm{v}(\text{结构})+\mathrm{lve}(\text{实例标注词})=\mathrm{tvlve}(\text{高结构实例标注词}) $$

 $$ \mathrm{D}(\text{矮})~\text{例如:}\mathrm{dilve}(\text{株})=\mathrm{d}(\text{矮})+\mathrm{i}(\text{植物})+\mathrm{lve}(\text{实例标注词})=\mathrm{dilve}(\text{矮植物实例标注词}) $$

 $$ \mathrm{Y}(\text{长})\text{例如:}y\mathrm{elve}(\text{条})=\mathrm{y}(\text{长})+\mathrm{e}(\text{动物})+\mathrm{lve}(\text{实例标注词})=\mathrm{yelve}(\text{长动物实例标注词}) $$

 $$ \mathbf{H}(\mathrm{短})~\mathrm{例如}:\mathrm{halve}(\mathrm{段})=\mathbf{h}(\mathrm{短})+\mathbf{a}(\mathrm{范围})+\mathrm{lve}(\mathrm{实例标注词})=\mathrm{halve}(\mathrm{短范围实例标注词}) $$

 $$ \mathrm{G}(\mathrm{宽})\mathrm{例如:}\mathrm{galve}(\mathrm{片})=\mathrm{g}(\mathrm{宽})+\mathrm{a}(\mathrm{范围})+\mathrm{lve}(\mathrm{实例标注词})=\mathrm{galve}(\mathrm{宽范围实例标注词}) $$

 $$ \mathrm{J}(\mathrm{窄})~例如:\mathrm{jalve}(\text{道})=\mathrm{j}(\mathrm{窄})+\mathrm{a}(\text{范围})+\mathrm{lve}(\text{实例标注词})=\mathrm{jalve}(\text{窄范围实例标注词}) $$

 $$ \mathrm{S}(\text{软})\text{例如:}\mathrm{sulve}(\text{包})=\mathrm{s}(\text{软})+\mathrm{u}(\text{容器})+\mathrm{lve}(\text{实例标注词})=\mathrm{sulve}(\text{软容器实例标注词}) $$

 $$ K(\text{硬})~\text{例如}:k\mathrm{olve}(\text{块})=k(\text{硬})+o(\text{物体})+\mathrm{lve}(\text{实例标注词})=k\mathrm{olve}(\text{硬物体实例标注词}) $$

 $$ c(\text{部})\text{例如:colve(些)}=c(\text{部})+o(\text{物体})+lve(\text{实例标注词})=colve(\text{部物体实例标注词}) $$

 $$ \mathrm{R}(\mathrm{群})~\mathrm{例如}:\mathrm{relve}(\mathrm{群})=\mathrm{r}(\mathrm{群})+\mathrm{e}(\mathrm{动物})+\mathrm{lve}(\mathrm{实例标注词})=\mathrm{relve}(\mathrm{群动物实例标注词}) $$

<!-- Page 75 -->

## 第 31 节 标注词篇

!bug> Laloxv@aliyun.com

Laloxv 标注词：用来标注一个词或句节的语法属性（引用，实例，语况）的虚词

引用标注词：用来标注一个词为引用的标注词

由指示代词加标注词尾 v[ü]组成

 $$ \begin{aligned}\mathrm{如:}1a(\mathrm{远指示代词})+v(\mathrm{标注词尾})=1av(\mathrm{远引用标注词})\\1q(\mathrm{近指示代词})+v(\mathrm{标注词尾})=1ov(\mathrm{近引用标注词})\end{aligned} $$

    lo(近指示代词)+ v(标注词尾)= lov(近引用标注词)
定向引用标注词:由方位代词加标注词尾 v[ü]组成
例如:ta(上面那)+ v(标注词尾)= tav(上方远引用标注词)
    to(上面这)+ v(标注词尾)= tov(上方近引用标注词)
    da(下面那)+ v(标注词尾)= dav(下方远引用标注词)
    do(下面这)+ v(标注词尾)= dov(下方近引用标注词)
    wa(前面那)+ v(标注词尾)= wav(前方远引用标注词)
    wo(前面这)+ v(标注词尾)= wov(前方近引用标注词)
    ba(后面那)+ v(标注词尾)= bav(后方远引用标注词)
    bo(后面这)+ v(标注词尾)= bov(后方近引用标注词)
实例标注词:用来标注一个词为实例的标注词 lve[lüe]
例如:lve nakv (标注名词 nakv 为一个实例:一块石头)
具象实例标注词:由表示形的辅音字母和表示类的元音字母加实例标注词 lve 组成//详见《量词篇》
例如:j(窄)+ a(范围)+ lve(实例标注词)= jalve(窄范围实例标注词)
例如:k(硬)+ o(物体)+ lve(实例标注词)= kolve(硬物体实例标注词)
例如:y(长)+ e(动物)+ lve(实例标注词)= yelve(长动物实例标注词)
语况标注词:用来标注一个句节为 假设 限定 因由 条件 等语况的标注词
结构:由接续助词的前单元加标注词尾 v[ü]组成
例如:eo_(略此)+ v(标注词尾)= eav(无论)//无关语况
    ia_(非此)+ v(标注词尾)= iav(如非)//限定语况
    ao_(因此)+ v(标注词尾)= aov(因为)//因由语况
    ei_(为此)+ v(标注词尾)= eiv(只要)//条件语况
    ie_(纵此)+ v(标注词尾)= iev(纵然)//有利语况
    ai_(之时)+ v(标注词尾)= aiv( 当 )//即时语况
    iu_(虽此)+ v(标注词尾)= iuv(虽然)//不利语况
    ui_(除此)+ v(标注词尾)= uiv(不仅)//排除语况
    ou_(如此)+ v(标注词尾)= ouv(就是)//确定语况
    ua_(若此)+ v(标注词尾)= uav(假如)//假设语况
复合语况标注词:由两个接续助词的前单元加标注词尾 v[ü]组成的语况标注词
例如:ie_(纵此)+ ua_(若此)+ v(标注词尾)= ieuv(纵使)//有利假设语况
    iu_(虽此)+ ua_(若此)+ v(标注词尾)= iuuav(即使)//不利假设语况
    ia_(非此)+ ua_(若此)+ v(标注词尾)= iauav(万一)//意外假设语况

<!-- Page 76 -->

## 第 32 节 仪式化特定情况用语

仪式化特定情况用语:在特定情况下使用的没有字面意思或字面意思弱化的一段很有仪式感的语言就是在特定情形下可以像顺口溜一样大声喊出来的一长串很有仪式感的语言

例如:日语中的 ariyado gozaymasu

韩语中的 yobusiyo

原本:Laloxv 语是想通过分类拟音借短语的方式从日韩语言中将这类用语挖过来用但是:分类拟音借短语的书写冗长 在口语方面通用性和兼容性也存在很大的问题再考虑到仪式化特定情况用语在口语中可能会被非常频繁地使用

于是:在新版本的 Laloxv 语中引入了专门的仪式化特定情况用语并废除拟音借短语

Laloxv 特定情况用语:由 一个双元音分类和一个特定用语主干及一个语气助词 三部分构成

例如:ai(分类)+ liesei(主干)+ wyo(语气助词)= ailieseiyo(特定情况用语)

ou(分类)+ ruiniu(主干)+ wyo(语气助词)= ouruiniuyo(特定情况用语)

注意!因为同一分类的情况用语主干的元音构成是固定的

所以在书写时可以省略掉情况用语主体的元音部分

例如:ailieseiyo(你好)一般写成 ailsyo(你好)

aisieleiyo(早安)一般写成 aislyo(早安)

注意!Laloxv 特定情况用语尾部的语气助词是可以更换的

例如:ails(你好)+ wya(强感叹)= ailsya(你好呀)

ails(你好)+ wmo( 询问 )= ailsmo(你好吗)

ails(你好)+ wlo( 强调 )= ailslo(还好啦)

注意!每个 Laloxv 特定情况用语又分为 全格 简格 和 急用格 三种形式

例如:ailsyo(你好)就有 ailsyo ailyo ail 三种形式

全格:ailsyo(你好) //一般用于比较郑重的场合或情形

简格:ailyo(你好)  //一般用于比较随意的场合或情形

急用格:ail(你好)    //一般在比较紧急或繁忙的情形下才用

特定情况用语规范:急用格用在紧急或繁忙时

初次见面打招呼要用全格

在正式场合所有人都要用全格

平辈同级或亲密朋友间用简格

对上级长辈要用全格以示礼貌

对下级晚辈要用简格以示亲切

赞扬责骂用全格表示程度严重

赞扬责骂用简格表示程度一般

仪式化特定情况用语分类表：

eo [否定] 例如:eondyo(否定 不解 不知 不明)

ia [确定] 例如:iadlyo(肯定 了解 知道 明白)

ao [责骂] 例如:aodxyo(麻烦 烦人) aoglyo(恶心 不耻)  aosgyo(傻瓜 笨蛋)

ei [赞扬] 例如:eiknyo(可爱) eidnyo(聪明) eihlyo(很棒)

ie [祝福] 例如:iellyo(祝你健康)

ai [问候] 例如:aindyo(喂) ailsyo(你好) aislyo(早上好) aidlyo(晚上好)

ai [再见] 例如:aiklyo(挂了) ainlyo(再见)

iu [关心] 例如:iulsmo(你还好吗 有什么问题吗 需要帮助吗)

ui [慰问] 例如:uidryo(没事的 没关系的 没问题的 不要紧的)

ou [抱歉] 例如:ournyo(对不起)

ua [抱怨] 例如:uasrbo(去死吧 强烈否定) uasryo(该死 见鬼) uaglya(我的天呀)

仪式化特定情况用语各分类的元音构成表

分类 eo>ia>ao  例如:eondyo(否定)  = eoniadaoyo(否定)

分类 ia>ao>ei  例如:iadlyo(了解)  = iadaoleiyo(了解)

分类 ao>ei>ie  例如:aodxyo(麻烦)  = aodeixieyo(麻烦)

分类 ei>ao>ia  例如:eiknyo(可爱)  = eikaoniayo(可爱)

分类 ie>ei>ao  例如:iellyo(祝健康)= ieleilaoyo(祝健康)

分类 ai>ie>ei  例如:aindyo(喂)    = ainiedeiyo(喂)

分类 ai>iu>ui  例如:ainlyo(再见)  = ainiuluiyo(再见)

分类 iu>ui>ou  例如:iulsmo(还好吗)= iuluisoumo(还好吗)

分类 ui>ou>ua  例如:uidryo(没事的)= uidouruayo(没事的)

分类 ou>ui>iu  例如:ourlyo(对不起)= ouruiliuyo(对不起)

分类 ua>ou>ui  例如:uasryo(该死)  = uasouruiyo(该死)

<!-- Page 77 -->

## 第 33 节 缩写规则

Laloxv语缩写:Laloxv语的缩写有 单词缩写 词组缩写 两种
单词缩写:用于简写一个单词的全小写辅音字母缩写
例如:tasoto(下雨天)->缩写= tst
    catudo( 火山 )->缩写= ctd
注意!动词在单词缩写时动词头缀不变
例如:ocatudo(火山将喷发)->缩写= octd
注意!动词及他语尾和形容词尾中的'y'在单词缩写时要替换为字符'>'
例如:atay(要飞向)->缩写= at>
    kasy(金属味)->缩写= ks>
注意!动词及他语尾和副词尾中的'w'在单词缩写时要替换为字符'<'
例如:itaw(正飞在)->缩写= it<
    dalvɲw(常年)->缩写= dlɲ<
注意!在单词缩写时词首的程度元音应被替换为数字
例如:uito(蓝天)->缩写= 7t
    aoqy(红的)->缩写= 2q>
    iarw(零次)->缩写= 1r<
注意!单词缩写一般用于文章中频繁重复的单词或特定领域中的标识
注意!首次出现的单词一般不会使用缩写方式
词组缩写:用于简写一个词组的全大写辅音字母缩写
例如:taijay bvqo(高清晰度影像)->缩写= TB
注意!在动词词组缩写中动词头缀应以小写方式放在缩写前
例如:lole otay tato(我将飞向天空)->缩写= oLTT
注意!在词组缩写中以程度元音开头的单词应被缩写成数字
例如:lole itaw uito(我正飞在蓝天)->缩写= iLT7
注意!词组缩写前的动词头缀是可替换的
例如:iLT7->替 i 为 a = aLT7(我要飞在蓝天)

<!-- Page 78 -->

aloxv 语读音规则：Laloxv 语的读音规则很简单就以下五条
一.默认轻声说：Laloxv 语中的所有音节的默认声调为轻声
因为:轻声是最容易发生变调的声调在不同的情绪和情形下
二.声调自然变:如果你不小心把默认轻声读成了其他声调也是正确的
因为：Laloxv 语把声调的频段空出来留给情感的自然表达 让语言更有人情味
三.动头要清晰:动词头缀的发音要清晰独立 把 a'o 读成 ao 是不允许的
四.接尾要模糊:及他语尾和标签尾中的 w 和 y 的发音 用余气轻轻带过稍稍拖长
五.无尾有停顿:没有连接尾连接的单词间要有一个小停顿
例如:itato (小停顿) lole
对比:itatoy(不用停顿)lole

<!-- Page 79 -->

<table><tr><td>oxv 语序规则:</td><td>在新的 Laloxv 语序规则中动词和动词的指向是可分离的这样和指向分离的动词就可以放在句子中的任意位置而动词的指向依旧紧贴在目标词之上从而实现语序的自由</td></tr><tr><td>例如:</td><td>lole adalφy dadado //SVO 主谓宾语序 汉语 英语我 要乘车向 某地</td></tr><tr><td>可写成:</td><td>lole ay dadado adalφ //SOV 主宾谓语序 日语 韩语我 要向 某地 乘车</td></tr><tr><td>可写成:</td><td>adalφ lole ay dadado //VSO 谓主宾语序 西伯来语 阿拉伯语乘车 我 要向 某地</td></tr><tr><td>可写成:</td><td>adalφy dadado lole //VOS 谓宾主语序 斐济语 玛雅语族要乘车向 某地 我</td></tr><tr><td>可写成:</td><td>ay dadado adalφ lole //OVS 宾谓主语序 克林贡语 Hixkaryana 语要向 某地 乘车 我</td></tr><tr><td>可写成:</td><td>ay dadado lole adalφ //OSV 宾主谓语序 Xavante 语 Jamamadi 语要向 某地 我 乘车</td></tr><tr><td>注意!</td><td>动词和指向分离的另一个好处就是一个动词可以有多个指向</td></tr><tr><td>例如:</td><td>adw tato atw dado ay qayo apou要在之下 天空 在之上 大地 向 太阳 狂奔</td></tr></table>

<!-- Page 80 -->

Laloxv 比较级Laloxv语使用十个程度元音来表示不同的比较级
例如：eo ia ao ei ie ai iu ui ou ua
不只 稍略 次 常 较 很 更 最
注意!这十个程度元音只有镶嵌在形容词中才能作为比较级使用
例如:teo(不高) tia(只高) tao(稍高) tei(略高) tie(次高)
tai(常高) tiu(较高) tui(很高) tou(更高) tua(最高)
例如:peo(不强) pia(只强) pao(稍强) pei(略强) pie(次强)
pai(常强) piu(较强) pui(很强) pou(更强) pua(最强)
注意!其他词要带有比较级就必须和镶嵌有比较级的形容词组词
例如:tua(最高)+ dado (大地)= tuado(最高峰)
saso (水)+ zui (很暗)= sazui( 很脏 )
tou(更高)+ y(形容词尾)= touy (更高的)
比较级分组:在Laloxv语中这十个比较级被分成四组 极高组 一般组 轻微组 否定组
极高组{ui(极高原级) ou(极高比较级) ua( 最高级 ) }
一般组{ie(次比较级) ai( 一般原级 ) iu( 一般比较级 ) }
轻微组{ia(最低原级) ao(轻微比较级) ei(次轻微比较级) }
否定组{eo( 否定级 ) }

<!-- Page 81 -->

## 第 37 节 数量表达规则

Laloxv语数量表达：

    简单数量形容词:由表示数的程度元音加数量形容词尾 ry组成

        例如:eo(0)+ ry(数量尾)= eory(零个的)

            ao(2)+ ry(数量尾)= aory(两个的)

            ai(5)+ ry(数量尾)= airy(五个的)

            ua(9)+ ry(数量尾)= uary(九个的)

    简单数量名词:由简单数量形容词名词化而来

        例如:eory(零个的)->替换 y 为 e= eore(零)

            aory(两个的)->替换 y 为 e= aore(二)

            uary(九个的)->替换 y 为 e= uare(九)

    比喻数量形容词:由名词加数量形容词尾 ry组成

        例如:tato(天空)+ ry(数量尾)= tary(天量的)

            lvla(整体)+ ry(数量尾)= lvry(全数的)

    比喻数量名词:由比喻数量形容词名词化而来

        例如:tary(天量的)->替换 y 为 e= tare(名词:天量)

            lvry(全数的)->替换 y 为 e= lvre(名词:全数)

    带数位数量形容词:由多个带数位的程度元音加数量形容词尾 ry组成

        例如:s(十)+ ia(1)+ g(个)+ ou(8)+ ry(数量尾)= siagoury(十八个的)

            b(百)+ 1(ia)+ s(十)+ 8(ou)+ ry(数量尾)= b1s8ry(一百八十个的)

            k(千)+ ou(2)+ b(百)+ ie(4)+ ry(数量尾)= koubiery(两千四百个的)

        注意!在带数位表数时空的数位是可以省略的

        例如:w(万)+ 2(ou)+ g(个)+ 4(ie)+ ry(数量尾)= w2g4ry(两万零四个的)

        注意!大数位表数时空的大数位不能省略

        例如:k(千)+ ia(1)+ w(万)+ eo(0)+ ry(数量尾)= kiaweory(一千万个的)

    小数表示:使用小数位表示小数点后的数位

        例如:ei(3)+ d(小数位)+ ia(1)+ d(小数位)+ ie(4)= eidiadiery(三点一四的)

        小数位:d(小数点后的数位)

        数位:g(个) s(十) b(百) k(千)

        大数位:w(万) y(亿) z(兆) j(京)

    带数位数量名词:由带数位数量形容词名词化而来

        例如:siagoury(十八个的)->替换 y 为 e= siagoure(十八)

            waogiery(两万零四个的)->替换 y 为 e= waogiere(两万零四)

            yiakiaweory(一亿一千万个的)->替换 y 为 e= yiakiaweore(一亿一千万)

            geidiadiery(三点一四的)->替换 y 为 e= geidiadiere(三点一四)

    带注解数量形容词:由注解名词加其他数量表示加数量形容词尾 ry组成

        例如:cucv(注解:空缺)+ s(十)+ ai(5)+ ry(数量尾)= cusairy(负五十的)

    编号表示:由注解 fvfa(名字)+ 其他数量表示+ ry(数量形容词尾)组成

        例如:fvfa(注解:名字)+ b(百)+ ai(5)+ ry(数量尾)= fvbairy(五百号的)

    概数表示:由注解 gvga(模糊)+ 其他数量表示+ ry(数量形容词尾)组成

        例如:gvga(注解:模糊)+ k(千)+ ai(5)+ ry(数量尾)= gvkairy(约五千的)

    负数表示:由注解 cucv(空缺)+ 其他数量表示+ ry(数量形容词尾)组成

        例如:cucv(注解:空缺)+ s(十)+ ai(5)+ ry(数量尾)= cusairy(负五十的)

    序数表示:由注解 vuvv(位置)+ 其他数量表示+ ry(数量形容词尾)组成

        例如:vuvv(注解:位置)+ g(个)+ ai(5)+ ry(数量尾)= vugairy(第五的)

    倍数表示:由注解 rurv(重复)+ 其他数量表示+ ry(数量形容词尾)组成

        例如:ruv(注解:重复)+ b(百)+ ao(2)+ ry(数量尾)= rubaory(两百倍的)

    分数表示:由 其他数量表示+ 注解 fuvf(分支)+ 其他数量表示+ ry(数量形容词尾)组成

        例如:s(十)+ ia(1)+ fuvf(分支)+ g(个)+ ai(5)+ ry= siafugairy(十分之一的)

    带注解数量名词:由带注解数量形容词名词化而来

        例如:fvbairy(五百号的)->替换 y 为 e= fvbaire(五百号)

            gvkairy(约五千的)->替换 y 为 e= gvkaire(约五千)

            cusairy(负五十的)->替换 y 为 e= cusaire(负五十)

            vugairy( 第五的 )->替换 y 为 e= vugaire( 第五 )

            rubaory(两百倍的)->替换 y 为 e= rubaore(两百倍)

            siafugairy(十分之一的)->替换 y 为 e= siafugaire(十分之一)

<!-- Page 82 -->

## 第 38 节 颜色表达规则

Laloxv语颜色表达：

程度元音颜色：直接使用程度元音的颜色含义造词

例如：ui(蓝)+ tato(天空)= uito(蓝天)

    ua(黑)+ nano(土 )= uano(黑土)

简单色形容词：用程度元音的颜色含义加颜色形容词尾 qy 来描述颜色

例如：ui(蓝)+ qy(颜色尾)= uiqy(蓝色的)

    ao(红)+ qy(颜色尾)= aoqy(红色的)

    ie(黄)+ qy(颜色尾)= ieqy(黄色的)

简单颜色名词：由简单色形容词名词化而来

例如：uiqy(蓝色的)->替换 y 为 e= uiqe(名词:蓝色)

    aoqy(红色的)->替换 y 为 e= aoqe(名词:红色)

    ieqy(黄色的)->替换 y 为 e= ieqe(名词:黄色)

引用色形容词：通过名词加颜色形容词尾 qy 的方式来引用名词的颜色

例如：tato(天空)+ qy(颜色尾)= taqy(天空色的)

    kako(金 )+ qy(颜色尾)= kaqy(金属色的)

    nano(土 )+ qy(颜色尾)= naqy(泥土色的)

引用颜色名词：由引用色形容词名词化而来

例如：taqy(天空色的)->替换 y 为 e= taqe(名词:天空色)

    kaqy(金属色的)->替换 y 为 e= kaqe(名词:金属色)

    naqy(泥土色的)->替换 y 为 e= naqe(名词:泥土色)

引用简单色形容词：通过名词加程度元音加颜色形容词尾 qy 的方式来引用名词的颜色

例如：tato(天空)+ ui(蓝)+ qy(颜色尾)= tauiqy(天蓝色的)

    kako(金 )+ ie(黄)+ qy(颜色尾)= kaieqy(金黄色的)

引用简单颜色名词：由引用简单色形容词名词化而来

例如：tauiqy(天蓝色的)->替换 y 为 e= tauiqe(名词:天蓝色)

    kaieqy(金黄色的)->替换 y 为 e= kaieqe(名词:金黄色)

一数精确色形容词：由程度元音加表示色相偏移的一位数字加颜色形容词尾而来

例如：ao(红)+ 9(偏橙 9 度)+ qy(颜色尾)= ao9qy(偏橙九度红色的)

    ui(蓝)+ 3(偏紫 3 度)+ qy(颜色尾)= ui3qy(偏紫三度蓝色的)

    ia(白)+ 5(偏黑 5 度)+ qy(颜色尾)= ia5qy(偏黑五度白色的)

两数精确色形容词：由程度元音加色相偏移数加泛白数加颜色形容词尾而来

例如：ie(黄)+ 9(偏绿 9 度)+ 3(泛白 3 度)+ qy= ie93qy(偏绿 9 泛白 3 度黄色的)

    ou(紫)+ 4(偏红 4 度)+ 5(泛白 5 度)+ qy= ou45qy(偏红 4 泛白 5 度紫色的)

三数精确色形容词：由程度元音+色相偏度+泛白度+发暗度+颜色形容词尾而来

例如：iu(青)+ 6(偏蓝 6)+ 2(泛白 2)+ 5(暗 5 度)= iu625qy(偏蓝 6 白 2 暗 5 度青的)

    ei(橙)+ 7(偏黄 7)+ 4(泛白 4)+ 3(暗 3 度)= ei743qy(偏黄 7 白 4 暗 3 度橙的)

六数精确色形容词：由程度元音+色相偏度+泛白度+发暗度+颜色形容词尾而来//一般用在专业方面

例如：ao(红)+25(偏橙 25%)+12(泛白 12%)+ 34(暗 34%)= ao251234qy

    ui(蓝)+19(偏紫 19%)+09(泛白 9%度)+00(暗 0 度)= ui190900qy

精确颜色名词：由精确色形容词名词化而来

例如：ao9qy(偏橙九度红的)->替换 y 为 e= ao9qe(偏橙九度红)

    ou45qy(偏红 4 泛白 5 度紫的)->替换 y 为 e= ou45qe(偏红 4 泛白 5 度紫)

    iu625qy(偏蓝 6 白 2 暗 5 度青的)->替换 y 为 e= iu625qe(偏蓝 6 白 2 暗 5 度青)

    ao251234qy->替换 y 为 e= ao251234qe(偏橙 25%泛白 12%暗 34%度红)

<!-- Page 83 -->

## 第 39 节 图形表达规则

!bug> Laloxv@aliyun.com

Laloxv 语图形表达：

简单形状形容词:由表示边数的程度元音加形状形容词尾 zy 而来

例如:ai(5)+ zy(形状尾)= aizy(五边形的)

    ie(4)+ zy(形状尾)= iezy(四边形的)

    ei(3)+ zy(形状尾)= eizy(三角形的)

    ao(2)+ zy(形状尾)= aozy(角线形的)

    ia(1)+ zy(形状尾)= iazy(单线形的)

    eo(0)+ zy(形状尾)= eozy( 圆形的 )

简单图形名词:由简单形状形容词名词化而来

例如:iezy(四边形的)->替换 y 为 e= ieze(四边形)

    eizy(三角形的)->替换 y 为 e= eize(三角形)

    eozy( 圆形的 )->替换 y 为 e= eoze( 圆形 )

引用形状形容词:由用于引用形状的名词加形状形容词尾 zy 而来

例如:nano(土)+ zy(形状尾)= nazy(粉状的)

    yayo(星)+ zy(形状尾)= yazy(星形的)

    xixu(心)+ zy(形状尾)= xizy(心形的)

    caco(火)+ zy(形状尾)= cazy(焰形的)

引用图形名词:由引用形状形容词名词化而来

例如:nazy(粉状的)->替换 y 为 e= naze(粉末)

    yayo(星形的)->替换 y 为 e= yaze(星形)

    xixu(心形的)->替换 y 为 e= xize(桃心)

拟音借字形状名:在 Laloxv 语中有些形状名用的是拟音借字

例如:lquid(球)

    lzu(柱)

    lzui(锥)

拟音形状形容词:由拟音借字形状名形容词化而来

例如:lquid(球)+ zy(形状尾)= lqidzy(球形的)

    lzui(锥)+ zy(形状尾)= lzuizy(锥形的)

特殊形状形容词:由 边型+ 边数 + 形状形容词尾 组成

例如:v2zy(菱形的)= v(角线边)+ 2(两边)+ zy(形状尾)= v2zy(角边两边形的)

    j4zy(圆角方形的)=j(曲端边)+4(四边)+ zy(形状尾)= j4zy(曲端边四边形的)

特殊图形名词:由特殊形状形容词名词化而来

例如:v2zy(菱形的)->替换 y 为 e= v2ze(菱形)

    j4zy(圆角方形的)->替换 y 为 e= j4ze(圆角方)

    v5zy(五角星形的)->替换 y 为 e= v5ze(五角星)

各种边型：

L(直线边) 例如:l4ze(矩形    ) l0ze(圆形    ) l3ze(三角形)

Y(长线边) 例如:y4ze(长方形) y0ze(椭圆形) y3ze(等腰三角形)

T(竖线边) 例如:t4ze(竖方形) t0ze(竖椭圆) t3ze(锐等三角形)

H(横线边) 例如:h4ze(横方形) h0ze(横椭圆) h3ze(钝等三角形)

X(等线边) 例如:x4ze(正方形) x0ze(正圆形) x3ze(等边三角形)

Z(同斜边) 例如:z4ze(斜方形) z0ze(斜椭圆形) z3ze(倾斜三角形)

M(对斜边) 例如:m4ze(梯形    ) m0ze(蛋圆形)

J(曲端边) 例如:j4ze(圆角方) j2ze(胶囊形) j3ze(圆角三角)

V(角线边) 例如:v1ze(角线    ) v0ze(水滴形) v2ze(菱形) v3ze(三角星) v5ze(五角星)

C(凹弧边) 例如:c2ze(弯月形) c3ze(瘦三角) c4ze(瘦方形) c0ze(圆缺形)

D(凸弧边) 例如:dwze(流线形) d3ze(胖三角) d4ze(胖方形) d0ze(圆突形) d5ze(五瓣花形)

W(齿线边) 例如:w0ze(齿轮) w2ze(齿条) w3ze(刺三角) w4ze(刺方形)

S(波线边) 例如:s0ze(波轮) s2ze(波条)

G(环线边) 例如:g0ze(环) g4ze(边四环)

<!-- Page 84 -->

Laloxv 语句子构成:在 Laloxv 语句中句子是由各种语件构成的语块(语件组织块)组织而成的

    Laloxv 语的语件:语言组织的基础件

        例如:单独语件 粘贴语件 连接语件 结构语件 嵌入语件 隐含语件 修饰语件

    单独语件:无须依附其他语件而独立存在的语件

        例如:名词 代词 专用名词 都属于单独语件

    粘贴语件:必须粘贴在其他语件上才存在的语件

        例如:形容词 副词 标注词 都属于粘贴语件

    连接语件:用于连接两个语件或语块的语件

        例如:接续助词 及他动词 都属于连接语件

    结构语件:用于组织多个语件或语块的语件

        例如:并列助词结构 介&动词结构 都是结构语件

    嵌入语件:用于向语块内嵌入语块的语件

        例如:注解代词(系代词) 就是嵌入语件

    隐含语件:隐形的单独件

        例如:    就是隐含语件//因为是隐形的所以你看不见

    修饰语件:一些对句子构成影响不大的语件

        例如:叹词 语气助词 等就是修饰语件

Laloxv 语的语块:由一个或多个语件构成的语件组织块

        例如:单独语块 连接语块 结构语块 嵌入语块 缺省语块 附加语块

    单独语块:由零个至多个粘贴语件依附于一个单独语件组成的语块

        例如:形容词 1 形容词 2 名词 //由两个形容词和一个名词构成的单独语块

        例如:名词 //由一个单独的名词构成的单独语块

    连接语块:由一个连接语件和一个语块组成的语块

        例如:接续助词 语块 //由一个接续助词和一个语块构成的连接语块

    结构语块:由一个结构语件或多个其他语件组成的语件

        例如:介词 名词 1 介词 名词 2 动词 //由名词和一个介&动词结构构成的结构语块

            名词 1 并列助词 名词 2 并列助词//由名词和一个并列助词结构构成的结构语块

    嵌入语块:由一个嵌入语件和一个语块组成的语块

        例如:注解代词 语块//由一个注解代词和一个语块构成的嵌入语块

    缺省语块:由零个至多个粘贴语件依附于一个隐含语件组成的语块

        例如:形容词 //由一个形容词和一个隐含语件构成的缺省语块

        例如:    //由一个单独的隐含语件构成的缺省语块

    附加语块:由修饰语件构成的语块

一些常见句子组织模型:

    DHD 句型:[单独语块][连接语块[单独语块]]

        例如:lole  aday  yaido

            我  要行向    远方

    DNT 句型:[单独语块[嵌入语块{结构语块}]]

        例如:vavo laa  itaw  tato

            人    那    正飞在  天空(那个飞在天空的人)

    DHNT 句型:[单独语块][连接语块[嵌入语块{结构语块}]]

        例如:lole  iqow laa vavo iy yaido itato

            我    正看着  那    人    向    远方    飞去

    DHDNT 句型:[单独语块][连接语块[单独语块[嵌入语块{结构语块}]]]

        例如:lole  iqow vavo laa iy yaido itato

            我    正看着  人    那    向    远方    飞去

    DHDR 句型:[单独语块][连接语块[单独语块]]...[连接语块[单独语块]]

        例如:lole iqow tato idow dado igow fafo

            我    看着  天空    踏着  大地  听着    风

    THT 句型:{结构语块}[连接语块{结构语块}]

        例如:lole uyaify çudo  iuia  ixoy  la

            我    远离了  家乡  虽此却    思念着    那里

<!-- Page 85 -->

DDV 句型:{并列结构语块 [单独语块],[单独语块]...[单独语块]]}
例如:vMin yt vLi yt vWag yt
小明 和 小丽 和 小王

DDS 句型:{介动结构语块>[单独语块]>[单独语块]...>[单独语块]]}
例如: adw tato atw dado ay qayo apou
要在之下 天空 在之上 大地 向 太阳 狂奔

DDSNT 句型{介动结构语块>[单独语块]>[嵌入语块{结构语块}]}
例如: adw laa ruyo irhayo ay yaido ada
要在之下 那 群星 闪耀着 向 远方 行(要在群星闪耀之下向远方行)

ZHD 句型:[缺省语块][连接语块[单独语块]]
例如: aday yaido
要行向 远方

ZHDD 句型:[缺省语块][连接语块[单独语块]][单独语块]
例如: aday yaido lole
要行向 远方 我

ZNT 句型:[缺省语块[嵌入语块{结构语块}]]
例如:laa itaw tato
那 正飞在 天空

ZNTD 句型:[缺省语块[嵌入语块{结构语块}]][单独语块]
例如:laa itaw tato lov vavo
那 正飞在 天空 这 人

ZHNT 句型:[缺省语块][连接语块[嵌入语块{结构语块}]]
例如: iqow laa vavo iy yaido itato
正看着 那 人 向 远方 飞去

ZHNTD 句型[缺省语块][连接语块[嵌入语块{结构语块}]][单独语块]
例如: iqow laa vavo iy yaido itato lole
正看着 那 人 向 远方 飞去 我

ZHDR 句型:[缺省语块][连接语块[单独语块]]...[连接语块[单独语块]]
例如:iqow tato idow dado igow fafo
看着 天空 踏着 大地 听着 风

ZHDRD 句型[缺省语块][连接语块[单独语块]]...[连接语块[单独语块]][单独语块]
例如:iqow tato idow dado igow fafo lole
看着 天空 踏着 大地 听着 风 我

<!-- Page 86 -->

## 第 41 节 词性变换规则

!bug> Laloxv@aliyun.com

名词转动词:通过 名词+ 动词头缀 的方式可将名词转为动词
例如:a(动词头缀)+ qoqe(眼睛)= aqoqe(要看)

名词转形容词:通过 名词+ 静态标签尾 的方式可将名词转为形容词
例如:tato(天空)+ y(通用静态标签尾)= tatoy(天空的)

名词转副词:通过 名词+ 动态标签尾 的方式可将名词转为副词
例如:dado(大地)+ w(通用动态标签尾)= dadow(处处地)

名词转代词:通过 引用标注词+ 名词 的方式可将名词转为代词
例如:lav(引用标注词)+ hihu(手)= lav hihu(那只手)

动词转名词:通过 实例标注词+ 动词 的方式可将动词转为名词
例如:lve(实例标注词)+ itato(飞着)= lve itato(飞行)

动词转代词:通过 引用标注词+ 动词 的方式可将动词转为代词
例如:lav(引用标注词)+ itato(飞着)= lav itato(那个飞的)

动词转形容词:通过 实例标注词+ 动词+ 静态标签尾 的方式将动词转为形容词
例如:lve(实例标注词)+ itato+ y(通用静态标签尾)= lve itatoy(飞行的)

形容词转名词:通过 将形容词词尾中的 y 替换为 e 可将形容词转为名词
例如:aoqy(红色的)->替换 y 为 e= aoqe(红色)

形容词转代词:先将形容词转为名词再将名词转为代词
例如:lav(引用标注词)+ aoqe(红色)= lav aoqe(那红色的)

副词转名词:副词不能转为名词

<!-- Page 87 -->

仿汉谚文字：用于将 Laloxv 语子串文字转为方块字的方块拼音字

<table><tr><td colspan="4">Mo 11 W 11 N 11</td></tr></table>

<!-- Page 88 -->

注意！仿汉谚文是可以加偏旁后用来转写 分类拟音借字 和 关联拟音借动字例如：

加偏旁用于转写分类拟音借字

楻[rgo] 镊[kvo] 滉[sle] 馀[bao] 椹[rguì] 栫[rhua]

猼[xmao] 镈[ktie] 梏[rsu] 洚[shai] 焞[csao] 浣[swo]

橒[ryie] 铓[ying] 镊[kqian] 镫[kgai] 滖[syio] 猲[xbao]

鳑[xni] 濞[sgeng] 嫄[pjian] 鹑[xji] 淂[shui] 垥[nta]

珒[tfang] 滬[slang] 淳[stao] 浚[sxi] 镱[kgang] 悍[pfu]

鸰[xya] 垅[xlang] 垅[xiong] 埸[nni] 倖[vban] 逵[hda]

柉[rzi] 魋[zhuì] 魕[zmei] 镕[?da] 浚[s&ang] 铰[kxi]

榹[ryong] 镒[kvv] 侥[vlo] 違[hfan] 堞[nlou] 坊[tdia]

加偏旁用于转写关联拟音借动字

捨[honr]跻[dotr]瞻[qowr]呓[cocl]捨[hadr]

聍[gotl]捲[howr]捋[hotr]跧[dotl]辞[sotr]

髡[lowc]髢[logh]矇[qogr]踭[dotr]帥[lopr]

懡[xolr]悛[xoxr]恊[xojl]揚[homc]咿[cohr]

殒[kokt]惕[xonh]捍[hoth]搒[hobc]踭[dopc]

捴[holr]聨[otr]捋[hopr]悛[xokc]瞻[qodl]

踞[dadt]毓[oll]舵[socr]艮[okc]悛[xoxl]

<!-- Page 89 -->

## 第 43 节 格物心语传统汉字

格物心语传统汉字:在Laloxv语的仿汉谚文书写中插用传统的简体汉字

    尽管:仿汉谚文能够将Laloxv语字串文字转换成方块文字

    但是:仿汉谚文也有其自身的不可克服的局限性

    列如:在转换像意音基础词这类辅音重复的单词时

        会生成两个非常相似的双胞胎字非常单调难看

    为此:Laloxv语引入了88个传统简体汉字

        在出现双胞胎字的时候用来替换其中的任意一个

    注意!使用传统汉字替换后的单词读音不变

    例如:LA世[读音:lalo] //LA表示转成仿汉谚文后的la

        世LO[读音:lalo] //LO表示转成仿汉谚文后的lo

        LO身[读音:lole] //LO表示转成仿汉谚文后的lo

        身LI[读音:leli] //LI表示转成仿汉谚文后的li

        LI身[读音:lilu] //LI表示转成仿汉谚文后的li

    注意!除了上述引入的88个传统汉字外

        还有一些好看的汉字被作为拟音借字的书法体被引入

    例如:花[rhua] 草[rcao] 鸟[xnib] 鱼[xyv] 虫[xcog]

        龙[xlog] 虎[xhuu] 兽[xsou] 鬼[zgui] 魂[zhun]

88 个替换用传统汉字表：

88个自决用代实现权于表：

lalo  lole  leli  lilu  lulv  lula

\世/  \  身  /  \物/  \全/

xaxo  xoxe  xexi  xixu   xuxv  xvxa

\命/  \  心  /  \中/  \部/

tato  tote  teti  titu   tutv  tvta

\天/  \  头  /  \顶/  \共/

dado  dode  dedi  didu   dudv  dvda

\地/  \  足  /  \底/  \元/

wawo  wowe  wewi  wiwu   wuwv  wvwa

\况/  \  面  /  \正/  \直/

babo  bobe  bebi  bibu   bubv  bvba

\历/  \  背  /  \反/  \间/

papo  pope  pep i pipu   pupv  vpva

\父/  \  膀  /  \右/  \力/

mamo  mome  memi  mimu   mumv  vmva

\母/  \  臂  /  \左/  \觉/

nano  none  neni  ninu   nunv  nvna

\土/  \  腹  /  \质/  \同/

fafo  fofe  fefi  fifu   fufv  fvfa

\风/  \  肤  /  \表/  \异/

yayo  yoye  yeyi  yiyu   yuyv  yvya

\星/  \  指  /  \支/  \向/

<!-- Page 90 -->

haho hohe hehi hihu huhv hvha

\电/ \ 手 / \合/ \系/

saso sose sesi sisu susv svsa

\水/ \ 舌 / \软/ \变/

kako koke keki kiku kukv kvka

\金/ \ 牙 / \固/ \定/

qaqo qoqe qeqi qiqu quqv qvqa

\光/ \ 目 / \空/ \开/

zazo zoze zezi zizu zuzv zvza

\影/ \ 脸 / \阻/ \闭/

raro rore rerir riru rurv rvra

\木/ \ 毛 / \群/ \量/

caco coce ceci cicu cucv cvca

\火/ \ 口 / \缺/ \需/

gago goge gegi gigu gugv gvga

\音/ \ 耳 / \旁/ \虚/

jajo joje jeji jiju juvv jvja

\气/ \ 鼻 / \主/ \实/

varphio spoe eqofi equ quofv evpa

\时/ \ 脐 / \源/ \因/

vavo vove vevi vivu vuvv vvva

\人/ \ 膀 / \位/ \果/

<!-- Page 91 -->

1elin

你好

w'wawo  lilum?

什么情况   她（她还好吗？）

y'yvya leli?

什么名字 你 (你叫什么名字?)

1'lei?

你是谁

1'leli leli?

你是谁 你

v'vavo leli?

什么人 你

vanvo

好人

Iole yv vTangmu yv

我 是 汤姆 哟

Iole oyvyay vBoman

我 将名叫 波曼

Iole iyvyay vBoman

我 名叫 波曼

lala leli?

哪里 你 (你在哪里?)

alala leli?

要哪里 你 (你要去哪里?)

Iole adalφy xSanghai

我 要坐车去 上海

abay laa ayaigoy lo

要记得 那 打电话给我

en lole ua'oyaigo wla

好 我 一定会打电话 啦

o'otaso   faito

会不会下雨  明天

eo'otaso

不会下雨

igangoy lov lanlo

歌颂着 这 美丽的世界

Iole ahutvy tudotv aqoy laa qayo efu

我 要登上 山顶 去看 那 太阳 出

anfu leli

请出去 你

<!-- Page 92 -->

第 44 节 格物心语简单句

<table><tr><td>annu</td><td></td></tr><tr><td>请进</td><td></td></tr><tr><td>anvφ</td><td></td></tr><tr><td>请坐</td><td></td></tr><tr><td>ancery</td><td>sca</td></tr><tr><td>请喝</td><td>茶</td></tr><tr><td>xoxen</td><td></td></tr><tr><td>谢谢</td><td></td></tr><tr><td>anla</td><td></td></tr><tr><td>再见</td><td></td></tr></table>

<!-- Page 93 -->

文言文形成猜想:文言文应该是一种专用于记录的略缩书面语言

可能是因为文言文最初的记录介质是竹简的缘故吧

竹简昂贵而且书写艰难还非常沉重不便运输

出于偷懒也罢 节俭也罢 还是方便思想的传播也罢

我们的古人在刻竹简的时候肯定有非常充分的理由去缩词略句

渐渐的这种本来是被窘迫硬件逼出来的应对手段成了一种风格

并在一代代读书人的传递中固化成了有自己独特的语法的语言

即便在纸张取代竹简成为主要的书写介质后的两千多年时间里

仍然凭借其不断扩充的海量记录文本成为中国的主要书面语言

文言文存续危机：作为书面语言一直持续使用了两千多年的文言文

几乎记录了中国的整个历史与大部分的重要典籍

但是到了近代这种生命力顽强的语言却濒临死亡

白话文的兴起与传统私塾至科举教育体系的崩溃是一方面的原因

最主要的原因还是在于文言文本身太过难学难用了

一种与日常口语脱离的一词多意 一意多词 动名复用型书面语言

要学习这种语言几乎没有其他捷径 唯一的方法就是多读

由浅至深地把各种前人典籍读至滚瓜烂熟然后 才能够学写文章

这过程像极了开发人工智能中的训练神经网络

但问题是这个学习过程没有个一二十年时间根本不可能有所成就

快节奏的现代人能够静下心来不学数理化只读圣贤书吗

如此难学的文言文之所以能够无畏千年代代相传至现代

就是因为有个叫读书人的群体顽固到近乎偏执地坚持读写文言文

但是现在这个群体还有吗 额。。。也许还有 不过都学英语去了

脱离了使用者的文言文 不再有新的文本产生 旧有文本渐渐被淡忘

文言文事实上的死亡也就进入了倒计时

互补：那边传承千年的古老语言正在慢慢地接近死亡

这边有的语言却还在为能活上一次而默默努力

格物心语是一种为跨母语交流而创造的人工语言

格物心语有精简高效的基础词根造词系统

通过这两百多个基础词根可组合成大部分常用单词

格物心语能以任何语序来说或写并能通过统一的规则来理解不同的语序

格物心语还可以通过带有分类的拟音来向各种不同的语言借词

因为带有分类的缘故这些借词即使不被认识仍然可以知道它大概是什么

基于这些先进特性格物心语本来应该是跨母语交流的最佳语言

但是国际通用语言这片红海事实上已经被英语所占据了

拥有两任超级大国以及近三百年来的大部分重要文本加持的英语

不是像格物心语这种势单力孤重要文本为零的人工语言能够与之竞争的

格物心语的当务之急并非鸡蛋碰石头似的去和英语争抢国际语用户

而是寻找专属于自己的独特生存方式和应用场景

好在这个问题在格物心语诞生之初就已经被有所考虑

所以格物心语才会被设计成一种能够适应不同语序以及借词的寄生语言

只是没有想到那些本来活得很好的语言却根本不需要使用其他辅助语言

所以格物心语要想活就必须嫁接到一种强大却濒死的语言上与其生死与共

而文言文这种延续千年的且濒临死亡的古老书面语言就是最佳的嫁接对象

一.延续千年的文言文有数量庞大的重量级文本

这正好弥补了格物心语重要文本不足的缺陷

二.文言文文法简练与语法相关的词汇量并不大

这使得格物心语的嫁接工作能更容易地开展

三.文言文是书面语言不需要考虑口语上的适配

四.文言文濒临死亡其原有的生态基本消失殆尽

格物心语嫁接以后不用担心旧有生态的竞争

同样的物心语的嫁接也能使文言文受益

有像格物心语这种简单易学的语言作为辅助语言

文言文难学难用的情况将被彻底改变

通过格物心语的注解拟音字将文言文中的多义词转化为一义词

从而显著地降低文言文的学习难度

<!-- Page 94 -->

词义注解拟音字：带有词义注解的拼音文字 //格物心语用来兼容文言文的主要手段

结构:由一个不发声的 Laloxv 语的单词或语法元素的缩写加拟音音节组成

结构:由 └ 不受声的 LaTeX 语的单词或语法元素的缩写加拟音音节组成
例如:28(aou:因此就)+  &φ('而'的拟音)=  28&φ(而)//2(ao) 8(ou)
    55(aiai:之时并)+  &φ('而'的拟音)=  55&φ(而)//5(ai)
    77(uiui:除此还)+  &φ('而'的拟音)=  77&φ(而)//7(ui)
    yk(yk:对等并列)+  &φ('而'的拟音)=  yk&φ(而)
    yj(yj:单选并列)+  yi('抑'的拟音)=  yjyi(抑)
    ?e(lele:谁)     +  su('孰'的拟音)=  ?esu(孰)//问号开头表示疑问代词
    ?v(lvlv:何)     +  he('何'的拟音)=  ?vhe(何)
    !v(cucv:没有人)+  mo('莫'的拟音)=  !vmo(莫)//叹号开头表示空代词
    %a(  la :那)     +  bi('彼'的拟音)=  %abi(彼)//百分号开头表示一般代词

注意!Laloxv 语中的语法元素也能用来作注解用

例如：程度元音注解拟音字

9(ua:最)+ ji ('极'的拟音)= 9ji (极)
8(ou:更)+ geg('更'的拟音)= 8geg (更)

例如：动词头缀注解拟音字

a'(a_:要)+ yv ('欲'的拟音)= a'yv (欲)
o'(o_:将)+ j1g('将'的拟音)= o'j1g(将)

例如：情态变换注解拟音字

:情态变换注解拟音字
9'(ua:可能性极大)+ dig('定'的拟音)= 9'dig(定)
9'(ua:可能性极大)+ bi ('必'的拟音)= 9'bi (必)

例如：关系间缀注解拟音字

t'(_t_ : 上)+ sag('上'的拟音)= t'sag(上)
d'(_d_ : 下)+ xia('下'的拟音)= d'xia(下)

注意！由于词义注解拟音字的注解头缀带宽有限并不能用来注解全部的文言文单词因此只有大部分的文言文虚字及部分常用的实词可以使用注解拟音字来注解对于那些不能使用注解拟音字注解的单词 Laloxv 语提供了次一级的注解方案

例如：形容词分类拟音字，副词分类拟音字，关联拟音借动字，分类拟音借字

注意！这些次级注解方案的注解数量没有限制但注解比较模糊只有一个大概的分类因此在用次级注解方案注解一些生僻词时需要另行对生僻词进行解释

例如:m>(_my:女用形容词尾)+ yao('窈'的拟音)= m>yao(窈):形容女性性格沉静
m>(_my:女用形容词尾)+ tib('窕'的拟音)= m>tib(窕):形容女性身材姣好

<!-- Page 95 -->

[文言文兼容模式之代词注解拟音字] 预先阅读 <代词篇>

代词注解拟音字:使用 Laloxv 语代词缩写来注解词义的拟音字
结构:由一个不发声的 代词缩写 加上一个 拟音音节 组成
例如:%a(la:那)+ si('是'的拟音)= %asi(是)
    %o(lo:这)+ yi('伊'的拟音)= %oyi(伊)
    %e(le:我)+ wu('吾'的拟音)= %ewu(吾)
    %i(li:你)+ φu('汝'的拟音)= %iφu(汝)
    %u(lu:他)+ qv('渠'的拟音)= %uqv(渠)
    %v(lv:其)+ qi('其'的拟音)= %vqi(其)
注意!符号'%'表示这是一个一般代词
注意!符号'?'表示这是一个疑问代词
例如:?a(lala:哪) + wu('恶'的拟音)= ?awu(恶)
    ?e(lele:谁) + su('孰'的拟音)= ?esu(孰)//包含你我他
    ?i(lili:谁) + s6('谁'的拟音)= ?is6(谁)//包含你他
    ?u(lulu:谁) + s6('谁'的拟音)= ?us6(谁)//不含你我
    ?v(lvlv:何) + he('何'的拟音)= ?vhe(何)
    ?r(roe:多少)+ ji('几'的拟音)= ?rji(几)
注意!如果符号'?'不在首位表示这是一个模糊代词
例如:v?(vax:有人)+ ho('或'的拟音)= v?ho(或)
    l?(lux:有的)+ ho('或'的拟音)= l?ho(或)
    v?(vas:某人)+ m8('某'的拟音)= v?m8(某)
    l?(lus:某物)+ m8('某'的拟音)= l?m8(某)
注意!符号'!'表示这是一个空代词
例如:!v(没有谁)+ mo('莫'的拟音)= !vmo(莫)
    !v(没有谁)+ mi('靡'的拟音)= !vmi(靡)
    !v(没什么)+ wu('毋'的拟音)= !vwu(毋)
    !v(没有谁)+ wu('无'的拟音)= !vwu(无)
    !v(没有谁)+ wag('罔'的拟音)= !vwag(罔)
注意!如果符号'!'不在首位表示这是一个他代词
例如:v!(其他人)+ ta('他'的拟音)= v!ta(他)
    l!(其他物)+ ta('它'的拟音)= l!ta(它)
注意!符号'~'表示这是一个群体代词注解拟音字
例如:~e(ler:我们)+ wub3("吾辈"的拟音)= ~ewub3(吾辈)
    ~i(lir:你们)+ &φc2("尔曹"的拟音)= ~i&φc2(尔曹)
注意!如果符号'~'不在首位表示这是一个泛指代词
例如:v-(varvor:每人)+ m3('每'的拟音)= v~m3(每)
注意!符号'*'表示这是一个独自代词注解拟音字
例如:*e(lolele:我自己)+ ji('己'的拟音) =  *eji(己)
    *e(lolele:我自己)+ zi('自'的拟音) =  *ezi(自)
    *i(lelili:你自己)+ zi('自'的拟音) =  *izi(自)
    *u(lilulu:他自己)+ zi('自'的拟音) =  *uzi(自)
    *e(lolele:我自己)+ sen('身'的拟音)= *esen(身)
注意!符号'^'表示这是一个引用代词
例如:^v(引用上文)+ zi('之'的拟音)= ^vzi(之)

<!-- Page 96 -->

文言文代词对应的代词注解拟音字：

彼  (%abi:那)

此  (%oci:这)

彼此(%abi %oci:彼此)

彼其(%abiqi:那)

此夫(%ocifu:这)

此若(%ociφo:这)

而  (%i&φ:你)

尔  (%i&φ:你)

匪  (%if3:你)//3= ei;

夫  (%afu:那,%ofu:这)

夫此(%ofuci:这)

夫其(%ufuqi:他,~ufuqi:他们)

夫是(%ofusi:这)

何  (?vhe:什么)

何等(?vheden:什么)

何谁(?uhes3:哪个)

何物(?vhewu:什么)

何许(?ahexv:哪里)

侯  (?vh8:什么)

或  (v?ho:有人,l?ho:有的)

几  (?rji:多少)

几多(?rjido:多少)

几何(?rjihe:多少)

几所(?rjiso:多少)

己  (*eji:自己)

今  (%ojin:这)

今是(%ojinsi:这)

厥  (%ujve:他)

每  (v~m3:每人,l~m3:每)

靡  (!ef3:没有人)

莫  (!umo:没有谁)

某  (v?m8:某人,l?m8:某物)

乃  (%in5:你,%on5:这)

其  (%vqi:人事物)

渠  (%uqv:他)

戎  (%iφog:你)

汝  (%iφu:你)

女  (%iφu:你)

若  (%iφo:你)

身  (*esen:自己)

时  (%osi:这,%vsi:人事物)

是  (%osi:这)

是夫(%osifu:这,%vsifu:人事物)

孰  (?esu:哪个)

孰谁(?usus6:谁)

谁  (?vs6:什么)

谁何(?us6he:哪个)

斯  (?vsi:这人事物)

他  (v!ta:其他人,l!ta:其他)

它  (v!ta:其他人,l!ta:其他)

佗  (v!to:其他人,l!to:其他)

罔  (!vwag:没有什么)

恶  (?awu:哪里)

恶许(?awuxv:哪里)

无  (!vwu:没有什么)

毋  (!vwu:没有什么)

吾  (%ewu:我)

许  (%oxv:这)

焉  (?ayan:哪里,?vyan:什么)

<!-- Page 97 -->

伊 (%oyi:这)

台 (%eyi:我)

已 (^vyi:引用上文的人事物)

以 (^vyi:引用上文的人事物)

庸何(?ayoghe:哪里,?vyoghe:什么)

庸孰(?uyogsu:谁)

予 (%eyv:我)

余 (%eyv:我)

者 (%uze:他)

朕 (%ezen:我)

之 (^vzi:引用上文的人事物)

止 ^vzi:引用上文的人事物)

兹 (%ozi:这)

乍 (φ?za:有时)

自 (*uzi:自己)

提示:Laloxv 语拟音与汉语拼音不同的地方

例如:ea(0) ia(1) ao(2) ei(3) ie(4) ai(5) iu(6) ui(7) ou(8) ua(9)

例如:ag<ang> og<ong> eg<eng> ig<ing> ug<ung> vg<vng>

    ij<iang> im<ian> ib<iao> vm<van>

    uj<uang> um<uan> id<iou> uh<uai>

<!-- Page 98 -->

## 第 47 节 介词注解拟音字

[文言文兼容模式之介词注解拟音字] 预先阅读 <介词篇>

介词注解拟音字:使用 Laloxv 语介词缩写来注解词义的注解拟音字
结构:由一个不发音的介词缩写(去掉动词头缀)加上拟音音节组成
例如:vy(avy:到)+ ji('及'的拟音)= vyji(及)
    zw(azw:于)+ yv('於'的拟音)= zwyv(於)
    vw(avw:从)+ zi('自'的拟音)= vwzi(自)
注意!在 Laloxv 语中双元音可写成数字形式
例如:ea(0) ia(1) ao(2) ei(3) ie(4) ai(5) iu(6) ui(7) ou(8) ua(9)
注意!在 Laloxv 语中'凭'与'趁'是一个词 凭稳定条件为凭 凭变化条件为趁

<table><tr><td>按</td><td>(ky&amp;an</td><td>: 按</td><td>)//明王之治天下也 缘法而治 按功而赏</td></tr><tr><td>比</td><td>(φybi</td><td>: 待</td><td>)//比至陈 车六七百乘 骑千余 卒数万人</td></tr><tr><td>比</td><td>(ypbi</td><td>: 较</td><td>)//今虽死乎此 比吾乡邻之死 则已后矣</td></tr><tr><td>比</td><td>(cwbi</td><td>: 为</td><td>)//寡人耻也 愿比死者一洒之</td></tr><tr><td>比及</td><td>(φybiji</td><td>: 待</td><td>)//求也为之 比及三年 可使足民</td></tr><tr><td>从</td><td>(vwcog</td><td>: 从</td><td>)//邺吏民大惊恐 从是以后不敢复言为河伯娶妇</td></tr><tr><td>从</td><td>(yycog</td><td>: 向</td><td>)//常从王媪 武负贳酒</td></tr><tr><td>迨</td><td>(qwd4</td><td>: 凭</td><td>)//迨天之未阴雨 澈彼桑土 绸缪牖户</td></tr><tr><td>怠</td><td>(φyd4</td><td>: 待</td><td>)//迨诸父异爨 内外多置小门 墙往往而是</td></tr><tr><td>逮</td><td>(qwd4</td><td>: 凭</td><td>)//逮夜至齐</td></tr><tr><td>当</td><td>(wwdag</td><td>: 在</td><td>)//好雨知时节 当春乃发生</td></tr><tr><td>方</td><td>(wwfag</td><td>: 在</td><td>)//方此时也 尧安在</td></tr><tr><td>方当</td><td>(wwfagdag:</td><td>在</td><td>)//方当盛汉之隆 愿勉旃</td></tr><tr><td>乎</td><td>(whu</td><td>: 在</td><td>)//楚人生乎楚 长乎楚 而楚语 不知其所受之</td></tr><tr><td>乎</td><td>(zwhu</td><td>: 于</td><td>)//行无高乎此矣</td></tr><tr><td>乎</td><td>(yyhu</td><td>: 向</td><td>)//或问乎曾西曰</td></tr><tr><td>及</td><td>(vyji</td><td>: 到</td><td>)//及庄公即位 为之请制</td></tr><tr><td>及</td><td>(qwji</td><td>: 凭</td><td>)//彼众我寡 及其未既济也 请击之</td></tr><tr><td>及</td><td>(ytji</td><td>: 同</td><td>)//时日曷表 予及汝皆亡</td></tr><tr><td>及</td><td>(vyji</td><td>: 到</td><td>)//爱其母 施及庄公</td></tr><tr><td>及至</td><td>(vyjizi</td><td>: 到</td><td>)//及至始皇 奋六世之余烈 振长策而御宇内 ......威振四海</td></tr><tr><td>洎</td><td>(vyji</td><td>: 到</td><td>)//洎周衰秦兴 采诗官废</td></tr><tr><td>暨</td><td>(vyji</td><td>: 到</td><td>)//暨武帝崇礼 始立乐府</td></tr><tr><td>暨</td><td>(ytji</td><td>: 同</td><td>)//东 母弟辰暨仲佗 石彄出奔陈</td></tr><tr><td>暨乎</td><td>(vyjihu</td><td>: 到</td><td>)//暨乎今岁 天灾流行</td></tr><tr><td>暨于</td><td>(vyjiyv</td><td>: 到</td><td>)//暨于汉家 以人食少 乃设常平以给之</td></tr><tr><td>暨臻</td><td>(vyjizen</td><td>: 到</td><td>)//性多嫌忌 果于杀戮 暨臻末年 弥以滋甚</td></tr><tr><td>将</td><td>(ytjij</td><td>: 同</td><td>)//眉将柳而争绿 面共桃而竞红</td></tr><tr><td>竟</td><td>(vyjij</td><td>: 到</td><td>)//有一母见信饥 饭信 竟漂数十日</td></tr><tr><td>披</td><td>(gwpi</td><td>: 在旁</td><td>)//临池观鱼 披林听鸟</td></tr><tr><td>任</td><td>(qwpen</td><td>: 凭</td><td>)//齐桓公任战而伯天下</td></tr><tr><td>率</td><td>(kysu4</td><td>: 按</td><td>)//诚率是道 相天下君 交畅旁达 施及无垠</td></tr><tr><td>顺</td><td>(swsun</td><td>: 经</td><td>)//曹操自江陵顺江东下</td></tr><tr><td>顺</td><td>(kysun</td><td>: 按</td><td>)//文王顺天理物 师用贤圣</td></tr><tr><td>投</td><td>(vytou</td><td>: 到</td><td>)//涉单车驱上茂陵 投暮入其里宅</td></tr><tr><td>为</td><td>(pww2</td><td>: 被</td><td>)//卒为天下笑</td></tr><tr><td>为</td><td>(cww2</td><td>: 为</td><td>)//臣请为王言乐</td></tr><tr><td>为</td><td>(cww2</td><td>: 为</td><td>)//天行有常 不为尧存 不为桀亡</td></tr><tr><td>谓</td><td>(cww2</td><td>: 为</td><td>)//亦不以众人之观易其情貌 亦不谓众人之不关不易其情貌</td></tr><tr><td>向</td><td>(yyxij</td><td>: 向</td><td>)//有人向张华说此事</td></tr><tr><td>循</td><td>(swxvn</td><td>: 经</td><td>)//若出于东方 观兵于东夷 循海而归 其可也</td></tr><tr><td>依</td><td>(gwyi</td><td>: 在旁</td><td>)//尚闻邺急 将兵万余人还救之 依西山来 东至阳平亭</td></tr><tr><td>依</td><td>(kyyi</td><td>: 按</td><td>)//依前圣以节中兮 喟凭心而历兹</td></tr><tr><td>已</td><td>(kwyi</td><td>: 据</td><td>)//人之所以为人者 何已也 曰:以其有辨也</td></tr><tr><td>以</td><td>(zyyi</td><td>: 以</td><td>)//君若以德缨诸侯 谁敢不服</td></tr><tr><td>以</td><td>(zyyi</td><td>: 以</td><td>)//宫之奇以其族行</td></tr></table>

<!-- Page 99 -->

<table><tr><td>以</td><td>(zyyi</td><td>: 以</td><td>)//复以弟子一人投河中</td></tr><tr><td>以</td><td>(qwyi</td><td>: 凭</td><td>)//君子不以言举人 不以人废言</td></tr><tr><td>因</td><td>(qwyin</td><td>: 凭</td><td>)//因其凶而攻之</td></tr><tr><td>因</td><td>(swyin</td><td>: 经</td><td>)//魏使人因平原君请从于赵 三言之 赵王不听</td></tr><tr><td>因</td><td>(qwyin</td><td>: 因</td><td>)//恩所加则思无因喜以谬赏 罚所及则思无因怒而滥刑</td></tr><tr><td>用</td><td>(zyyog</td><td>: 以</td><td>)//鲁人皆以儒教 而朱家用侠闻</td></tr><tr><td>用</td><td>(qwyog</td><td>: 凭</td><td>)//用善骑射 杀首虏多 为汉中郎</td></tr><tr><td>用</td><td>(vwyog</td><td>: 从</td><td>)//谋用是作 兵由此起</td></tr><tr><td>用</td><td>(pyyog</td><td>: 把</td><td>)//单于既得翕侯 以为自次王 用其姐妻之</td></tr><tr><td>由</td><td>(vwy8</td><td>: 从</td><td>)//由尧 舜至于汤 无不余岁</td></tr><tr><td>由</td><td>(qwy8</td><td>: 因</td><td>)//国家之败 由官邪也</td></tr><tr><td>犹</td><td>(vwy8</td><td>: 从</td><td>)//尺地莫非其有也 一民莫非其臣也 然而文王犹方百里起 是以难也</td></tr><tr><td>繇</td><td>(vwy8</td><td>: 从</td><td>)//繇是疏太子而爱淮阳王</td></tr><tr><td>于</td><td>(zwyv</td><td>: 于</td><td>)//射其左 越于车下 射其右 毙于车中</td></tr><tr><td>于</td><td>(zwyv</td><td>: 于</td><td>)//盘庚迁于殷</td></tr><tr><td>于</td><td>(zwyv</td><td>: 于</td><td>)//自绝于天 结怨于民</td></tr><tr><td>于</td><td>(zwyv</td><td>: 于</td><td>)//杞子自郑使告于秦</td></tr><tr><td>于</td><td>(zwyv</td><td>: 于</td><td>)//惟兹臣庶 汝其于予治</td></tr><tr><td>于</td><td>(zwyv</td><td>: 于</td><td>)//陈宫等沮其计 求救于术 劝布出战</td></tr><tr><td>于</td><td>(zwyv</td><td>: 于</td><td>)//天吏逸德 烈于猛火</td></tr><tr><td>于</td><td>(zwyv</td><td>: 于</td><td>)//忧心悄悄 愠于群小</td></tr><tr><td>于</td><td>(zwyv</td><td>: 于</td><td>)//人无于水监 当于民监</td></tr><tr><td>於</td><td>(zwyv</td><td>: 于</td><td>)//子路宿於石门</td></tr><tr><td>於</td><td>(zwyv</td><td>: 于</td><td>)//敏於事而慎於言</td></tr><tr><td>於</td><td>(zwyv</td><td>: 于</td><td>)//赵氏求救於齐</td></tr><tr><td>於</td><td>(zwyv</td><td>: 于</td><td>)//不义而富且贵 於我如浮云</td></tr><tr><td>於</td><td>(zwyv</td><td>: 于</td><td>)//王若知此 则无望民之多於领国也</td></tr><tr><td>於</td><td>(zwyv</td><td>: 于</td><td>)//郤克伤於矢 流血及屦</td></tr><tr><td>於</td><td>(zwyv</td><td>: 于</td><td>)//慈 於战则胜 以守则固</td></tr><tr><td>与</td><td>(ytyv</td><td>: 同</td><td>)//冬 与越人水战 大败越人</td></tr><tr><td>与</td><td>(ytyv</td><td>: 同</td><td>)//夫地大而不垦者 与无地同</td></tr><tr><td>与</td><td>(cwyv</td><td>: 为</td><td>)//汉王与义帝发丧</td></tr><tr><td>爱</td><td>(bwyum</td><td>: 在后</td><td>)//爱兹发迹 断蛇奋旅</td></tr><tr><td>缘</td><td>(kwyum</td><td>: 据</td><td>)//明君之治天下也 缘法而治 按功行赏</td></tr><tr><td>之</td><td>(zwzi</td><td>: 于</td><td>)//以容取人乎 失之子羽 以言取人乎 失之宰予</td></tr><tr><td>自</td><td>(vwzi</td><td>: 从</td><td>)//吾自卫反鲁</td></tr><tr><td>自从</td><td>(vwzicog</td><td>: 从</td><td>)//自从先君文王以至不穀之身 亦有不为爵劝 不为禄勉以忧社稷者乎</td></tr><tr><td>坐</td><td>(qwzuo</td><td>: 因</td><td>)//古者大臣有坐不廉而废者</td></tr></table>

例如:ea(0) ia(1) ao(2) ei(3) ie(4) ai(5) iu(6) ui(7) ou(8) ua(9)

例如:ag<ang> og<ong> eg<eng> ig<ing> ug<ung> vg<vng>

    ij<iang> im<ian> ib<iao> vm<van>

    uj<uang> um<uan> id<iou> uh<uai>

3.在拟音中有空辅音'\&' 空辅音与元音拼发音不变

例如：&2[2]

<!-- Page 100 -->

[文言文兼容模式之语况标注词注解拟音字] 预先阅读 <标注词篇>

语况标注词注解拟音字:使用 Laloxv 语况标注词缩写来注解词义的注解拟音字

结构:由一个不发音的语况标注词缩写加上拟音音节组成

例如:4v(iev:纵然)+ dilig("弟令"的拟音)= 4vdilig(弟令)

    9v(uav:假如)+ j1lig("假令"的拟音)= 9vj1lig(假令)

    8v(ouv:就是)+ j6lig("就令"的拟音)= 8vj6lig(就令)

    7v(uiv:不仅)+ f3te ("非特"的拟音)= 7vf3te (非特)

    7v(uiv:不仅)+ qidu ("岂独"的拟音)= 7vqidu (岂独)

    1v(iav:如非)+ zif3 ("自非"的拟音)= 1vzif3 (自非)

注意!复合语况标注词的缩写也可以用来注解拟音字的词义

例如:49v(ieuav:纵使)+ zogsi("纵使"的拟音)= 49vzogsi(纵使)

    69v(iuuav:即使)+ zegsi("正使"的拟音)= 69vzegsi(正使)

    19v(iauav:万一)+ towu ("脱误"的拟音)= 19vtowu (脱误)

注意!多音节的注解拟音字可以写成拆分形式用来与汉字作一一对应

例如:7vf3te = 7vf3 <te //拆分形式是为以后 仿汉谚文译汉字 作准备

    非特      非    特

接前拟音字:拆分形式中用符号'['标注的拟音字叫 接前拟音字

    接前拟音字表示该拟音字与前面的拟音字组成词共用前拟音字的词义注解

例如:7vf3 <te 中的 <te 就是一个接前拟音字

    非    特      特

文言文连词对应的语况标注词注解拟音字：

便 (6vbim :虽然)//便与先生成永决 九重泉下尽交期

便纵(4vbimzog:纵然)//便纵有千种风情 更与何人说

当 (9vdag :假如)//先祖当贤 后子孙必显

当使(9vdagsi :假如)//当使虎豹失其爪牙 则人必制之矣

弟令(4vdilig :纵然)//弟令事成 两主分争 患乃始结

非但(7vf3dan :不仅)//非但倒悬而已 又类辟 且病痱

非独(7vf3du :不仅)//非独贤者有是心也 人皆有之

非特(7vf3te :不仅)//人之所以为人 非特以二足而无毛也 以其有辨也

非徒(7vf3tu :不仅)//非徒无益 而又害之

非唯(7vf3w3 :不仅)//非唯小国之君为然也 虽大国之君亦有之

非止(7vf3zi :不仅)//斯乃非止人谋 抑亦天也

匪特(7vf3te :不仅)//匪特朕得人 乃卿善教子矣

匪唯(7vf3w3 :不仅)//匪唯无益 乃反为损

匪直(7vf3zi :不仅)//匪直蒲笋是丰 实亦偏饶菱藕

匪止(7vf3zi :不仅)//夏不谒客 亦无客至 匪止头巾不设 并衫履而废之

固 (8vgu :就是)//人固有一死 或重于泰山 或轻于鸿毛

及 (9vji :假如)//辱若可避 避之而已 及其不可避免 君子视死若归

即 (9vji :假如)//即有所取者 是商贾之人也

既 (7vji :不仅)//既有听之之明 又有振之之力

假 (9vj1 :假如)//假有斯事 亦庶钟期不失听也

假而(9vj1&φ :假如)//故向万物之美而不能嗛也 假而得间而嗛之则不能离也

假令(9vj1lig :假如)//假令仆伏法受诛 若九牛亡一毛 与蝼蚁何以异

假设(9vj1se :假如)//假设天下如曩时 ....

假之(9vj1zi :假如)//假之有人而欲南 无多 而恶北 无寡 ....

借 (9vj4 :假如)//借曰未知 亦既抱子

借如(9vj4φu :假如)//借如诸司清要之职 当用第一之人 ....

借使(9vj4si :假如)//借使子婴有庸主之才 仅得中佐 山东虽乱 三秦之地可全而有 ....

竟使(9vjigs1 :假如)//如扬州 过瓜州扬子桥 竟使遇哨 无不死

就 (8vj6 :就是)//就与孙刘不平 不过令吾不作三公而已

就令(8vj6lig :就是)//就令敌决可和 尽如伦议 天下后世谓陛下何如主也

令 (8vlig :假如)//令耕渔不争 陶器不窳 舜又何德而化

岂独(7vqidu :不仅)//君唯不遗德刑 以伯诸侯 岂独遗诸敝邑 敢私布之

且苟(9vq4g8 :假如)//且苟所附之国重 此必使王重矣

且如(9vq4φu :假如)//且如桓立 则恐诸大夫之不能相幼君也

<!-- Page 101 -->

且使(9vq4si :假如)//且使我有洛阳负郭田二顷 吾岂能佩相印乎

如 (9vpu :假如)//如复见文者 必唾其面而大辱之

如令(9vpulig :假如)//惜乎 子不遇时 如令子当高帝时 万户侯岂足道哉

如其(9vpuqi :假如)//如其粮竭兵微 亦宜早悟天命

如使(9vpusi :假如)//如使予欲富 辞十万而受万 是为欲富乎

如有(9vpuy8 :假如)//今秦 虎狼之国也 而君欲往 如有不得还 君得无为土偶人所笑乎

若苟(9vpoq8 :假如)//若苟有以籍口而复于寡君 君之惠也

若或(9vpoho :假如)//见贼可击之形 便出奇兵击之 若或未可 则当舒六军以游猎

若其(9vpoqi :假如)//战而捷 必得诸侯 若其不捷 表里山河 必无害也

若使(9vposi :假如)//若使天下兼相爱 爱人若爱其身 犹有不孝者乎

使 (9vsi :假如)//使秦破大梁而夷先王之宗庙 公子当以何面目立天下乎

虽 (6vs7 :虽然)//虽与之俱学 弗若之矣

虽使(6vs7si :虽然)//厚葬久丧 虽使不可以富贫 众寡 定危 治乱 然此圣王之道也

所 (9vso :假如)//所可道也 言之醜也

倘 (9vtag :假如)//倘皆法其君 奚若

倘或(9vtagho :假如)//倘或可采 瑜死不朽矣

倘若(9vtagpo :假如)//倘若果归言 共陶暮春时

脱 (9vto :假如)//脱因水旱 谷麦不收 恐百姓之心 不能如前日之宁帖

脱其(19vtoqi :万一)//脱其不胜 取笑于诸侯 失权于天下

脱若(19vtopo :万一)//汝等脱若万一蒙时主知遇 宜深慎言论 不可轻论人恶也

脱误(19vtowu :万一)//贫贱难可居 脱误有功 富贵可致

为 (9vw3 :假如)//是楚与三国谋出秦兵矣 秦为知之 必不救也

唯 (2vw3 :因为)//唯子之故 使我不能餐兮

无 (0vwu :无论)//且天之亡秦 无愚智 皆知之

乡 (9vxij :假如)//乡亡桓公 星逐坠地 中国其良绝矣

向使(9vxijsi :假如)//向使秦已并天下 行仁义 法先圣 陛下安得而有之

向令(9vxijlig:假如)//向令吴子胥从奢俱死 何异蝼蚁

向者(9vxijze :假如)//向者遇桀纣 必杀之矣

有如(9vy8pu :假如)//臣之兄已代父侯矣 有如卒 子当代 亚夫何说侯乎

正 (69vzeg :即使)//且盐铁 郡有余藏 正二国废 国家不足以为利害

正使(69vzegsi:即使)//正使死 何所惧 况不必死耶

只使(69vzisi :即使)//日月星宿 亦积气中之有光耀者 只使坠 亦不能有所中伤

自非(1vzif3 :如非)//唯圣人能外内无患 自非圣人 外宁必有内忧

自无(1vziwu :如非)//自无圣王 民散久矣

纵 (49vzog :纵使)//纵其有皮 丹漆若何

纵 (69vzog :即使)//纵不悉全 决不尽败

纵使(49vzogsi:纵使)//考之内教 纵使得仙 终当有死

纵令(69vzoglig:即使)//愿受驰驱 纵令公事不成 顓亦不辞灭族

<!-- Page 102 -->

## 第 49 节 接续助词注解拟音字

[文言文兼容模式之接续助词注解拟音字] 预先阅读 <接续助词篇>

<table><tr><td>接续助词注解拟字:使用 Laloxv 接续助词缩写来注解词义的拟音字结构:由一个不发声的 接续助词缩写 加上一个 拟音音节 组成例如:28(aoou:因此就)+ &amp;φ(&#x27;而&#x27;的拟音)= 28&amp;φ(而)41(ieia:纵此却)+ di(&#x27;第&#x27;的拟音)= 41di(第)83(ouei:如此以)+ yog(&#x27;用&#x27;的拟音)= 83yog(用)</td></tr></table>

<table><tr><td colspan="11">文言文连词对应的接续助词注解拟音字：</td></tr><tr><td>並</td><td>(85big</td><td>：如此并)//昔下宫之难</td><td>屠岸贾为之</td><td>娇以君命</td><td>並命群臣</td><td>非然</td><td>孰敢作乱</td><td></td><td></td><td></td></tr><tr><td>此</td><td>(88ci</td><td>：如此就)//有德此有人</td><td>有人此有土</td><td>有土此有财</td><td>有财此有用</td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>此以</td><td>(24ciyi</td><td>：因此才)//君子贤其贤而亲其亲</td><td>小人乐其乐而利其利</td><td>此以没世不忘也</td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>第</td><td>(41di</td><td>：纵此却)//生心实爱好</td><td>第虑父嗔</td><td>因直以情告</td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而</td><td>(77&amp;φ</td><td>：除此还)//美而艳</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而</td><td>(88&amp;φ</td><td>：如此就)//灭滑而还</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而</td><td>(55&amp;φ</td><td>：之时并)//入竟而问禁</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而</td><td>(28&amp;φ</td><td>：因此就)//勿以恶小而为之</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而</td><td>(22&amp;φ</td><td>：因此而)//林木茂而斧斤至焉</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而</td><td>(52&amp;φ</td><td>：之时而)//瓠巴鼓瑟而沉鱼出听</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而</td><td>(82&amp;φ</td><td>：如此而)//汉败楚</td><td>楚以故不能过荥阳而西</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而</td><td>(41&amp;φ</td><td>：纵此却)//美而无子</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而</td><td>(51&amp;φ</td><td>：之时却)//子温而厉</td><td>威而不猛</td><td>恭而安</td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而</td><td>(61&amp;φ</td><td>：虽此却)//玉无翼而飞</td><td>珠无胫而行</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而</td><td>(99&amp;φ</td><td>：若此则)//人不知而不愠</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而后</td><td>(84&amp;φh8</td><td>：如此才)//陷之死地而后生</td><td>置之亡地而后存</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而况</td><td>(87&amp;φk9g</td><td>：如此还)//管仲且犹不可召</td><td>而况不为管仲者乎</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>而又</td><td>(67&amp;φy8</td><td>：虽此还)//非徒无益</td><td>而又害之</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>故</td><td>(22gu</td><td>：因此而)//彼竭我盈</td><td>故克之</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>顾</td><td>(01gu</td><td>：略此却)//此在兵法</td><td>顾诸君不察耳</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>即</td><td>(98ji</td><td>：若此就)//今日不雨</td><td>明日不雨</td><td>即有死蚌</td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>兼</td><td>(85jim</td><td>：如此并)//余闲居寡欢</td><td>兼比夜已长</td><td>偶有名酒</td><td>无夕不饮</td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>况</td><td>(87kuj</td><td>：如此还)//蔓草犹不可除</td><td>况君之宠弟乎</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>况乎</td><td>(87kujhu</td><td>：如此还)//...</td><td>况乎以不贤人之招招贤人乎</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>况于</td><td>(87k9gyv</td><td>：如此还)//且庸人尚羞之</td><td>况于将相乎</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>乃</td><td>(75n5</td><td>：除此并)//非独政能也</td><td>乃其姐亦烈女也</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>乃后</td><td>(94n5h8</td><td>：若此才)//大忠无所拂悟</td><td>辞言无所击排</td><td>乃后申其辩智焉</td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>乃若</td><td>(05n5φo</td><td>：略此并)//是故君子有终身之忧</td><td>无一朝之患也</td><td>乃若所忧</td><td>则有之</td><td>...</td><td></td><td></td><td></td><td></td></tr><tr><td>丕</td><td>(22pi</td><td>：因此而)//三危既宅</td><td>三苗丕叙</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>丕乃</td><td>(22pin5</td><td>：因此而)//乃祖乃父丕乃告我高后</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>且</td><td>(85q4</td><td>：如此并)//大夫何罪</td><td>且吾不以一眚掩大德</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>且夫</td><td>(85q4fu</td><td>：如此并)//...</td><td>且夫有高人之行者</td><td>固见负于世</td><td>...</td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>且由</td><td>(87q4y8</td><td>：如此还)//见且由不得亟</td><td>而况得而臣之乎</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>且又</td><td>(85q4y8</td><td>：如此并)//...</td><td>且又淮北宋地</td><td>楚魏之所同愿也</td><td>...</td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>然</td><td>(61φan</td><td>：虽此却)//周勃厚重少文</td><td>然安刘氏者必勃也</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>然而</td><td>(81φan&amp;φ</td><td>：如此却)//此三臣者</td><td>岂不忠哉</td><td>然而不免于死</td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>然且</td><td>(47φanq4</td><td>：纵此还)//故衣食者</td><td>人之生利也</td><td>然且犹尚有节</td><td>...</td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>然故</td><td>(29φangu</td><td>：因此则)//非主之令而行之</td><td>虽有功利</td><td>罪死</td><td>然故下之事上也</td><td>如响之应声也</td><td></td><td></td><td></td><td></td></tr><tr><td>然则</td><td>(81φanze</td><td>：如此却)//...</td><td>是人情之所同欲也</td><td>然则从人之欲</td><td>则势不能容</td><td>物不能赡也</td><td></td><td></td><td></td><td></td></tr><tr><td>若夫</td><td>(05φofu</td><td>：略此并)//若夫志意修</td><td>德行厚</td><td>知虑明</td><td>生于今而志乎古</td><td>则是其在我者也</td><td></td><td></td><td></td><td></td></tr><tr><td>若乃</td><td>(05φon5</td><td>：略此并)//燕</td><td>则吾请以从矣</td><td>若乃梁</td><td>则吾乃梁人也</td><td>先生恶能使梁助之耶</td><td></td><td></td><td></td><td></td></tr><tr><td>是</td><td>(28si</td><td>：因此就)//非滋</td><td>是无以理人</td><td>非滋</td><td>是无以理财</td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>斯</td><td>(88si</td><td>：如此就)//得见君子者</td><td>斯可矣</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>虽然</td><td>(61s7φan</td><td>：虽此却)//诸侯之礼</td><td>吾未之学也</td><td>虽然</td><td>吾尝闻之矣</td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>遂</td><td>(88s7</td><td>：如此就)//师还</td><td>馆于虞</td><td>遂袭虞</td><td>灭之</td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>逐乃</td><td>(88s7n5</td><td>：如此就)//...</td><td>遂乃研覈阴阳</td><td>妙尽璇机之正</td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>所以</td><td>(28soyi</td><td>：因此就)//偷本非礼</td><td>所以不拜</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr><td>焉</td><td>(84yan</td><td>：如此才)//必知乱之所自起</td><td>焉能治之</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr></table>

<!-- Page 103 -->

焉乃 (88yann5 :如此就)//西王母为王谣 王和之 其辞哀 焉乃观日之出入 一日行万里

因逐 (88yins7 :如此就)//欲自杀以激荆卿 曰"..." 因隧自刎而死

用 (83yog :如此以)//谨尔侯度 用备不虞

用此 (28yogci :因此就)//... 用此将兵数困辱

用是 (28yogsi :因此就)//王前欲伐齐 员强谏 已而有功 用是反怨王

犹且 (47y8q4 :纵此还)//王者至尊 犹且不堪 况尔小人之类乎

犹然 (47y8φan :纵此还)//此皆学士所谓有道仁人也 犹然遭此灾 况以中材而涉乱世之末流乎

犹若 (47y8φo :纵此还)//中主犹若不能有其民 而况于暴君乎

犹尚 (37y8sag :为此还)//亲以宠逼 犹尚害之 况以国乎

又乃 (67y8n5 :虽此还)//非直费财 又乃费士

于时 (83yvsi :如此以)//我其夙夜 畏天之威 于时保之

於是 (88yvsi :如此就)//襄王闻之 颜色变作 身体战粟 於是乃以执珪授之为阳陵君 ...

於是乎(28yvsihu:因此就)//申人 鄫人召西戎以伐周 周於是乎亡

於是焉(28yvsiy1n:因此就)//... 於是焉河伯始旋其面目 望洋向若而叹

爱 (89yum :如此则)//弓矢斯张 干戈戚扬 爱方启行

爰及 (05yumji :略此并)//... 爱及楝宇器械 樵苏脂烛 莫非种植之物也

则安 (88ze&an :如此就)//文王诛四 武王诛二 周公卒业 至于成王则安无诛矣

则将 (87zejij :如此还)//危而不持 颠而不扶 则将焉用彼相矣

至 (05zi :略此并)//人有疾病 涕泣分食饮 至使人有功当封爵者 印刓敝 忍不能予

至夫 (05zifu :略此并)//君臣也者 以计合者也 至夫临难必死 尽智竭力 为法为之

至若 (05ziφo :略此并)//... 至若春和景明 波澜不惊 上下天光 一碧万顷

至于 (05ziyv :略此并)//大禹圣人 乃惜寸阴 至于众人 当惜分阴

兹故 (22zigu :因此而)//以余正四方 余恐德之不类 兹故不言

兹乃 (24zin5 :因此才)//立事 牧夫 准人则克宅之 克由绎之 兹乃俾乂

兹用 (88ziyog :因此就)//好生之德 洽于民心 兹用不犯于有司

<!-- Page 104 -->

## 第 50 节 并列助词注解拟音字

*ID> Laloxv@aliyun.com

[文言文兼容模式之并列助词注解拟音字] 预先阅读 <并列助词篇>

并列助词注解拟音字:使用 Laloxv 并列助词来注解词义的注解拟音字

结构:由一个不发音的 Laloxv 的并列助词加上拟音音节组成

例如:yg(主次并列)+ ji('及'的拟音)= ygji(及)

    yj(单选并列)+ yi('抑'的拟音)= yjyi(抑)

    yk(对等并列)+ &φ('而'的拟音)= yk&φ(而)

注意!由于在 Laloxv 语中将判断动词归为并列助词

    在注解判断动词时应使用并列助词注解拟音字

例如:yz(无关并列)+ f3('非'的拟音)= yzf3(非)

    yv(对应并列)+ n5('乃'的拟音)= yvn5(乃)

文言文连词对应的并列助词注解拟音字：

而 (yk&φ :对等并列)//男耕而女织

非 (yzf3 :无关并列)//子非鱼 安知鱼之乐

及 (ygji :主次并列)//田忌信然之 与王及诸公子逐射千金

即 (yvji :对应并列)//梁父即楚将项燕

暨 (ytji :多选并列)//东至海暨朝鲜

兼 (ytjim :多选并列)//宾称奉圭兼币

将 (ytjij :多选并列)//暂伴月将影 行乐须及春

乃 (yvn5 :对应并列)//吾乃梁人也

且 (yjq4 :单选并列)//王以天下为尊秦乎 且尊齐乎

如 (yjφu :单选并列)//方六七十 如五六十 求也为之 比及三年 可使足民

如 (ytφu :多选并列)//公如大夫入

岂若(ymqiφo:比弱并列)//且而与其从避人之士也 岂若从避世之士哉

孰若(ypsuφo:比强并列)//与其坐而待亡 孰若起而拯之

亡其(yjwuqi:单选并列)//君将攫之乎 亡其不与

妄 (yjwu :单选并列)//先生老俥欤 妄为楚国妖欤

妄其(yjwuqi:单选并列)//道固然乎 妄其欺不谷邪

与 (ytyv :多选并列)//子罕言利与命与名

抑 (yjyi :单选并列)//子将大灭卫乎 抑纳君而已乎

之 (ytzi :多选并列)//天子亲载耒耜 措之于参保介之御间

之 (yvzi :对应并列)//内之不能善事其亲戚 外之不能善事其君长

提示:Laloxv 语拟音与汉语拼音不同的地方

1. 在拟音中双元音可写成数字形式

例如:ea(0) ia(1) ao(2) ei(3) ie(4) ai(5) iu(6) ui(7) ou(8) ua(9)

2.在拟音中可以使用简写音节

2. 在该条件下可以使用同与各节

例如:ag<ang> og<ong> eg<eng> ig<ing> ug<ung> vg<vng>

    ij<iang> im<ian> ib<iao> vm<van>

    uj<uang> um<uan> id<iou> uh<uai>

3. 在拟音中有空辅音 ' & ' 空辅音与元音拼发音不变

例如：&a[a]

4. 'φ' 作辅音时相当于汉语拼音中的 'r'

'φ'作元音时相当于汉语拼音中的'er'

<!-- Page 105 -->

[文言文兼容模式之语气助词注解拟音字] 预先阅读 <语气助词篇>

语气助词注解拟音字:使用 Laloxv 语气助词缩写来注解词义的注解拟音字

结构:由一个不发音的语气助词缩写加上拟音音节组成

例如:wm(wma:确定性较小语气)+ hu('乎'的拟音)= wmhu(乎)

    wb(wba:确定性较大语气)+ yv('与'的拟音)= wbyv(与)

    ws(wsa:确定性很大语气)+ &φ('尔'的拟音)= ws&φ(尔)

    wl(wla:确定性最大语气)+ yi('矣'的拟音)= wlyi(矣)

    wy(wya:确定性转大语气)+ ye('也'的拟音)= wyye(也)

    wx(wxi:确定性转小语气)+ xi('兮'的拟音)= wxxi(兮)

    wz(wze:确定性清空语气)+ ze('者'的拟音)= wzze(者)

注意!在 Laloxv 新版中语气助词是按确定性大小来划分的//详见《语气助词篇》

例如:wma( 吗 )的确定性较小

    wba( 吧 )的确定性较大

    wsa(而已)的确定性很大

    wla( 啦 )的确定性最大

    wya( 呀 )的确定性由小转大

    wxi( 兮 )的确定性由大转小

    wze( 者 )的确定性清空为零

注意!文言文中的语气词连用应分开来译

例如:也乎= 也+ 乎 = wyye+ wmhu

注意!至于语气词连用的理解也是有一些规律的

例如:语气确定性相同的连用多半表示语气增强

    语气确定性不同的连用多半重要的是末尾那个

文言文语气对应的语气助词注解拟音字：

而已(ws&φyi:确定性很大语气)//我知种树而已 官理非吾业也

尔 (ws&φ :确定性很大语气)//翁曰 无他 但手熟尔

尔 (ws&φ :确定性很大语气)//非死则徒尔

耳 (ws&φ :确定性很大语气)//特与婴儿戏耳

耳 (ws&φ :确定性很大语气)//且壮士不死则已 死即举大名耳

夫 (wyfu :确定性转大语气)//今若是焉 悲夫

夫 (wyfu :确定性转大语气)//然则君之所读者 古人之糟粕已夫

夫 (wyfu :确定性转大语气)//吾歌 可夫

乎 (wmhu :确定性较小语气)//壮士 能复饮乎

乎 (wmhu :确定性较小语气)//日夜望将军至 岂敢反乎

乎 (wmhu :确定性较小语气)//日食饮得无衰乎

乎 (wyhu :确定性转大语气)//呜呼 孰知赋敛之毒有甚是蛇者乎

乎 (wyhu :确定性转大语气)//愿君顾先王之宗庙 姑反国率万人乎

且 (wyjv :确定性转大语气)//狂童之狂也且

忌 (wyji :确定性转大语气)//叔善射忌 又良御忌 抑磬控忌 抑纵送忌

来 (wyl5 :确定性转大语气)//虽然 若必有以也 尝以语我来

为 (wyw3 :确定性转大语气)//两君合好 夷狄之民何为来为

为 (wyw3 :确定性转大语气)//归休乎君 予无所用天下为

兮 (wxxi :确定性转小语气)//民离散而相失兮 方仲春而东迁

焉 (wlyim :确定性最大语气)//虽我之死 有子存焉

邪 (wmye :确定性较小语气)//今子欲以子之梁国而吓我邪

邪 (wmye :确定性较小语气)//由此观之 怨邪 非邪

邪 (wmye :确定性较小语气)//十人而从一人者 宁力不胜 智不若耶

邪 (wmye :确定性较小语气)//... 入楚则盗 得无楚之水土使民善盗邪

邪 (wmye :确定性较小语气)//言君臣邪 固当谏争

也 (wyye :确定性转大语气)//董狐 古之良使也

也 (wyye :确定性转大语气)//若潜师而来 国可得也

也 (wyye :确定性转大语气)//吾所以为此者 以先国家之急而后私仇也

也 (wyye :确定性转大语气)//攻之不克 围之不继 吾其还也

也 (wyye :确定性转大语气)//此谁也

也 (wyye :确定性转大语气)//鸟之将死 其鸣也哀

<!-- Page 106 -->

猗 (wxyi :确定性转小语气)//如有一介臣 断断猗无他伎

已 (wlyi :确定性最大语气)//布衣之侠 靡得而闻已

已 (wlyi :确定性最大语气)//此三者 其美德已

与 (wbyv :确定性较大语气)//孝悌也者 其为仁之本与

矣 (wlyi :确定性最大语气)//舟已行矣

矣 (wlyi :确定性最大语气)//孔子曰 诺 吾将仕矣

矣 (wlyi :确定性最大语气)//天下苦秦久矣

矣 (wlyi :确定性最大语气)//先生休矣

矣 (wlyi :确定性最大语气)//年几何矣

矣 (wlyi :确定性最大语气)//汉之广矣 不可泳思 江之永矣 不可方思

哉 (wyz5 :确定性转大语气)//先生欺余哉

哉 (wyz5 :确定性转大语气)//晋 吾宗也 岂害我哉

哉 (wyz5 :确定性转大语气)//此何鸟哉

哉 (wyz5 :确定性转大语气)//无若殷王受之迷乱 酗于酒德哉

则 (wyze :确定性转大语气)//百仞之山 任负车登焉 何则 陵迟故也

者 (wzze :确定性清空语气)//廉颇者 赵之良将也

止 (wlzi :确定性最大语气)//采薇采薇 薇亦作止 日归日归 岁亦莫止

只 (wyzi :确定性转大语气)//母也天只 不谅人只

文言文语气词连用对应的语气助词注解拟音字连用：

<table><tr><td>文音文语（词连用对应的语（助词在解读音字连用）：</td></tr></table>

<!-- Page 107 -->

[文言文兼容模式之语法元素注解拟音字]

预先阅读 <程度元音>
程度元音注解拟音字:使用 Laloxv 语程度元音数字形式来注解词义的注解拟音字
例如:9(ua:最)+ ji ('极'的拟音)= 9ji (极)
8(ou:更)+ geg('更'的拟音)= 8geg(更)
7(ui:很)+ sen('甚'的拟音)= 7sen(甚)
2(ao:稍)+ sao('稍'的拟音)= 2sao(稍)
3(ei:略)+ lve('略'的拟音)= 3lve(略)

预先阅读 <动词头缀>
动词头缀注解拟音字:使用 Laloxv 语动词头缀来注解词义的注解拟音字
例如:a'(a_:要)+ yv ('欲'的拟音)= a'yv (欲)
o'(o_:将)+ jij('将'的拟音)= o'jij(将) //可写成 o'jiag
i'(i_:正)+ zeg('正'的拟音)= i'zeg(正)
u'(u_:已)+ yi ('已'的拟音)= u'yi (已)
φ'(φ_:曾)+ ceg('曾'的拟音)= φ'ceg(曾)
φ'(φ_:曾)+ yi ('已'的拟音)= φ'yi (已)

预先阅读 <动词情态变换>
情态变换注解拟音字:使用 Laloxv 语情态变换头缀的数字形式来注解词义的注解拟音字
例如:9'(ua:可能性极大)+ dig('定'的拟音)= 9'dig(定)
9'(ua:可能性极大)+ bi ('必'的拟音)= 9'bi (必)
7'(ui:可能性较大)+ yig('应'的拟音)= 7'yig(应)
3'(ei:可能性较小)+ huo('或'的拟音)= 3'huo(或)
5'(ai:可能性一般)+ ke ('可'的拟音)= 5'ke (可)

预先阅读 <关系间缀>
关系间缀注解拟音字:使用 Laloxv 关系间缀来注解词义的注解拟音字
例如:t'(_t_:上)+ sag('上'的拟音)= t'sag(上)
d'(_d_:下)+ xia('下'的拟音)= d'xia(下)//可写成 d'x1
m'(_m_:左)+ zuo('左'的拟音)= m'zuo(左)
p'(_p_:右)+ you('右'的拟音)= p'you(右)
j'(_j_:前)+ qim('前'的拟音)= j'qim(前)
b'(_b_:后)+ hou('后'的拟音)= b'hou(后)

例如:ag<ang> og<ong> eg<eng> ig<ing> ug<ung> vg<vng>
    ij<iang> im<ian> ib<iao> vm<van>
    uj<uang> um<uan> id<iou> uh<uai>

<!-- Page 108 -->

[文言文兼容模式之形容词的注解] 预先阅读 <形容词篇>

形容词注解拟音字:通过使用部分 Laloxv 形容词缩写来注解词义的注解拟音字
结构:由一个不发音的形容词缩写加上拟音音节组成
例如:7q(uiqy:蓝色的)+ lan('蓝'的拟音)= 7qlan(蓝)//ui 转成数字 7
    4z(iezy:方形的)+ fag('方'的拟音)= 4zfag(方)
    5r(airy:五个的)+ wu ('五'的拟音)= 5rwu (五)
    7x(uixy:悲伤的)+ bei('悲'的拟音)= 7xbei(悲)
    4f(iefy:温暖的)+ wen('温'的拟音)= 4fwen(温)
    2s(aosy:辛辣的)+ xin('辛'的拟音)= 2sxin(辛)
注意!形容词注解头缀如果不以数字开头就必须保留词尾'y'
    这是为了与使用同一组缩写字符组合的副词注解头缀作区分
例如:tcy(ticy:脑残的)+ sa('傻'的拟音)= tcysa(傻)
    xcy(xicy:愚蠢的)+ yv('愚'的拟音)= xcyyv(愚)
注意!数位 个 十 百 千 万 亿 也可以用形容词注解拟音字来注解
例如:gry(giary:一个)+ ge ('个'的拟音)= gryge (个)
    sry(saory:二十)+ si ('十'的拟音)= srysi (十)
    bry(beiry:三百)+ b5 ('百'的拟音)= bryb5 (百)
    qry(qiery:四千)+ qim('千'的拟音)= qryqim(千)
    wry(wairy:五万)+ wan('万'的拟音)= wrywan(万)

形容词分类拟音字:使用 Laloxv 形容词尾缀缩写来标注形容词分类的拟音字
结构:由形容词尾缀的缩写作为标注头缀与拟音音节组合而成
例如:m>(_my:女用形容词尾)+ yao('窈'的拟音)= m>yao(窈)//可写成 m>y2
    m>(_my:女用形容词尾)+ tib('窕'的拟音)= m>tib(窕)//可写成 m>tiao
注意!由于形容词分类拟音字只是标注了词性与大概使用方向
    所以要另行对形容词分类拟音字作单独的词义注解
例如:m>yao 形容女性性格沉静
    m>tib 形容女性身材姣好
注意! &>表示通用形容词分类一般用来注解'的''之'这种形容词标注汉字
例如: &>+ zi('之'的拟音)= &>zi(之)//可恨之人的之

注意!纵然形容词注解拟音字能够同时注解形容词词义与发音
却受限于注解头缀的有限带宽只能用来注解常用形容词
而形容词分类拟音字虽然只能标注词性与大概使用方向
但胜在没有数量的限制可作为形容词注解拟音字的补充
由于形容词分类拟音字不带词义因而需要另行注解词义

示:LaoXv语拟音与汉语拼音不同的地方
1.在拟音中双元音可写成数字形式
例如:ea(0) ia(1) ao(2) ei(3) ie(4) ai(5) iu(6) ui(7) ou(8) ua(9)
2.在拟音中可以使用简写音节
例如:ag<ang> og<ong> eg<eng> ig<ing> ug<ung> vg<vng>
    ij<iang> im<ian> ib<iao> vm<van>
    uj<uang> um<uan> id<iou> uh<uai>
3.在拟音中有空辅音'&' 空辅音与元音拼发音不变
例如:&a[a]

<!-- Page 109 -->

[文言文兼容模式之副词的注解] 预先阅读 <副词篇>

副词注解拟音字:使用部分 Laloxv副词缩写来注解词义的拟音字
结构:由一个不发音的副词缩写加上拟音音节组成
例如:m4w(maiw:缓缓地)+ hum('缓'的拟音)= m4whum(缓)//ai转为数字形式
注意:副词注解头缀中有元音字符的要转为与之对应的伪装元音
例如:chm(cumw: 差点 )+ ca ('差'的拟音)= chmca (差)//u转为伪装元音 h
mxl(mvlw: 凡是 )+ fan('凡'的拟音)= mx1fan(凡)//v转为伪装元音 x
注意!副词注解头缀首位如果是数字必须在数字前加空辅音字母'&'
这是为了与使用同一组缩写字符组合的形容词注解头缀作区分
例如:&(空辅音字母)+ 1f(iafw:唯有)+ w3('唯'的拟音)= &1fw3(唯)
&(空辅音字母)+ 1v(iavw:首位)+ s8('首'的拟音)= &1vs8(首)

副词分类拟音字:使用 Laloxv副词尾缀来标注副词分类的拟音字
结构:由副词尾缀的缩写作为标注头缀与拟音音节组合而成
例如:m<(_mw:幅度副词尾)+ ca ('差'的拟音)= m<ca (差)
    l<(_lw:范围副词尾)+ fan('凡'的拟音)= l<fan(凡)
注意!由于副词分类拟音字只是标注了词义与大概的使用方向
所以需要另行对副词分类拟音字作单独的词义注解
注意! &<表示通用副词分类一般用来注解'地''而'这种副词标注汉字
例如: &<+ &φ('而'的拟音)= &&φ(而)//郁郁而终的而

注意!纵然副词注解拟音字能够同时注解副词的词义与发音
却受限于注解头缀的有限带宽只能用来注解常用副词
而副词分类拟音字虽然只能标注词性与大概使用方向
但胜在没有数量的限制可作为副词注解拟音字的补充
由于副词分类拟音字不带词义因而需要另行注解词义

例如:ea(0) ia(1) ao(2) ei(3) ie(4) ai(5) iu(6) ui(7) ou(8) ua(9)

'φ'作元音时相当于汉语拼音中的'er'

<!-- Page 110 -->

## 第 55 节 名词的注解

[文言文兼容模式之名词的注解]

基础词根注解拟音字:使用 Laloxv 基础词根缩写来注解词义的注解拟音字
结构:由不发声的基础词根缩写加符号'与拟音音节组成
例如:qa'(qaqo:光)+ g9g('光'的拟音)= qa'g9g(光)
    fa'(fafo:风)+ feg('风'的拟音)= fa'feg(风)
    ma'(mamo:妈)+ mu ('母'的拟音)= ma'mu (母)
    pa'(papo:爸)+ fu ('父'的拟音)= pa'fu (父)
    sa'(saso:水)+ s7 ('水'的拟音)= sa's7 (水)
    na'(nano:土)+ tu ('土'的拟音)= na'tu (土)
    ta'(tato:天)+ tim('天'的拟音)= ta'tim(天)
    ti'(titu:头)+ t8 ('头'的拟音)= ti't8 (头)

阶段名词注解拟音字:使用 Laloxv 分阶段名词缩写来注解词义的注解拟音字
结构:由不发声的分阶段名词缩写加符号'与拟音音节组成
例如:φ9'(φaua:最终)+ zog('终'的拟音)= φ9'zog(终)
    t8'(taou:夜晚)+ ye ('夜'的拟音)= t8'ye (夜)
    d2'(daao:春天)+ cun('春'的拟音)= d2'cun(春)
    d5'(daai:夏天)+ x1 ('夏'的拟音)= d5'x1 (夏)
    d7'(daui:秋天)+ qi8('秋'的拟音)= d7'qi8(秋)
    d8'(daou:冬天)+ dog('东'的拟音)= d8'dog(东)
    v1'(vaia:婴儿)+ yig('婴'的拟音)= v1'yig(婴)
    v3'(vaei:儿童)+ h5 ('孩'的拟音)= v3'h5 (孩)
    p3'(paei:男童)+ tog('童'的拟音)= p3'tog(童)

组合名词注解拟音字:使用 Laloxv 组合名词缩写来注解词义的注解拟音字
结构:由不发声的组合名词缩写加符号'与拟音音节组成
例如:yl'(yalo:宇)+ yv ('宇'的拟音)= yl'yv (宇)
    ts'(taso:雨)+ yv ('雨'的拟音)= ts'yv (雨)
    tj'(tajo:云)+ yvn('云'的拟音)= tj'yvn(云)
    ds'(daso:泉)+ qum('泉'的拟音)= ds'qum(泉)
    fn'(fano:沙)+ sa ('沙'的拟音)= fn'sa (沙)
    jn'(jano:尘)+ cen('尘'的拟音)= jn'cen(尘)
    tg'(tago:雷)+ l3 ('雷'的拟音)= tg'l3 (雷)
    dj'(dajo:雾)+ wu ('雾'的拟音)= dj'wu (雾)
    td'(tudo:山)+ san('山'的拟音)= td'san(山)
    dd'(dudo:谷)+ gu ('谷'的拟音)= dd'gu (谷)

分类拟音借字:Laloxv 语中专门用来从汉字中借字的借字工具//详见 <分类拟音借字>
结构:由一个不发音的分类字符加一个拟音音节组成
例如:x(xaxo:生命分类)+ yv (汉字'鱼'的拟音)= xyv (鱼)
    s(saso:水相关类)+ yv (汉字'渔'的拟音)= syv (渔)
    x(xaxo:生命分类)+ log(汉字'龙'的拟音)= xlog(龙)
    r(raro:木相关类)+ log(汉字'笼'的拟音)= rlog(笼)
    t( tφ:建筑分类)+ ta (汉字'塔'的拟音)= tta (塔)
    c( cφ:食物分类)+ fan(汉字'饭'的拟音)= cfan(饭)
    d(dado:地相关类)+ jig(汉字'京'的拟音)= djig(京)
    b( bφ:记录分类)+ xin(汉字'信'的拟音)= bxin(信)
    p( pφ:武器分类)+ jim(汉字'剑'的拟音)= pjim(剑)
    k(kako:金属分类)+ tog(汉字'铜'的拟音)= ktog(铜)
    z(zazo:阴影分类)+ big(汉字'病'的拟音)= zbig(病)
    z(zazo:阴影分类)+ gui(汉字'鬼'的拟音)= zgui(鬼)

注意!受限于注解头缀的有限带宽
名词注解头缀只能用来注解部分常用的名词
其余的大量名词就只能以分类拟音借字的方式来作补充
由于分类拟音借字只有分类注解没有词义注解
因此一些不常用的名词需要另行注解词义

<!-- Page 111 -->

## 第 56 节 动词的注解

[文言文兼容模式之动词的注解]

基础动词注解拟音字:使用 Laloxv基础词根转成动词的缩写来注解词义的注解拟音字
结构:将动词去掉动词头缀后的前两位字符交换位置后加字符'与拟音音节构成
例如:at'($tato:飞翔)+ f3 ('飞'的拟音)= at'f3 (飞)
    ih'($hihu:手拿)+ na ('拿'的拟音)= ih'na (拿)
    og'($goge:耳听)+ wen('闻'的拟音)= og'wen(闻)
    ad'($dado:行走)+ xig('行'的拟音)= ad'xig(行)
    ic'($cicu:嘴吃)+ si ('食'的拟音)= ic'si (食)
    an'($nano:掩埋)+ m5 ('埋'的拟音)= an'm5 (埋)
注意!如果动词第三四位是双元音的应在后加双元音对应的数字
例如:ap5'($pai:奔跑)+ ci ('驰'的拟音)= ap5'ci(驰)

组合动词注解拟音字:使用 Laloxv组合名词转成动词的缩写来注解词义的注解拟音字
结构:将动词去掉动词头缀后的前两位字符交换位置后连同第三位加字符'与拟音音
构成
例如:vsv'($svvv:移动)+ yi('移'的拟音)= vsv'yi(移)
    ihf'($hifu:抚摸)+ mo('摸'的拟音)= ihf'mo(摸)
    vlc'($lvcv:弥补)+ bu('补'的拟音)= vlc'bu(补)

分类拟音借词转动词:使用空态动词头缀'$'将分类拟音借词转成动词
例如:$(空态动词头缀)+ vdab(拟音借字:盗)= $vdab(动词:盗)

关联拟音借动字:Laloxv语中用来从汉字中借动作字的借字工具//详见 <关联拟音借动字>
结构:由一个动作相关的意音音节和一个拟音音节组成
例如:hohe(我手)+ na(汉字'拿'的拟音) ->替换 a 为 r= honr(手拿)
    hihu(他手)+ ti(汉字'提'的拟音) ->替换 i 为 l= hitl(手提)
    dedi(你脚)+ ti(汉字'踢'的拟音) ->替换 i 为 l= detl(脚踢)
    lilu(他身)+ wo(汉字'卧'的拟音) ->替换 o 为 c= liwc(身卧)
注意!在文言文兼容模式中使用关联拟音借动字时只有后音节发声

注意!基础动词注解拟音字用来注解部分常用的动词
分类拟音借词转动词用来应对作动词用的名词
剩下的所有动词都使用关联拟音借动字来注解
由于借动字的注解模糊所以需要另行注解词义

示:Laloxv 语拟音与汉语拼音不同的地方
1.在拟音中双元音可写成数字形式
例如:ea(0) ia(1) ao(2) ei(3) ie(4) ai(5) iu(6) ui(7) ou(8) ua(9)
2.在拟音中可以使用简写音节
例如:ag<ang> og<ong> eg<eng> ig<ing> ug<ung> vg<vng>
    ij<iang> im<ian> ib<iao> vm<van>
    uj<uang> um<uan> id<iou> uh<uai>
3.在拟音中有空辅音'&' 空辅音与元音拼发音不变
例如:&a[a]
4. 'φ'作辅音时相当于汉语拼音中的'r'
'φ'作元音时相当于汉语拼音中的'er'

<!-- Page 112 -->

## 第 57 节 成语的注解

[?存疑: 原文插图/图像块，纯文本无法完整表示]

刻    vw'ke(刻)= vw'($wvwa:标记)+ ke('刻'的拟音)= vw'ke(刻)
舟    lz8(舟)=    l( 机械分类 )+ z8('舟'的拟音)=    lz8(舟)//一种木制的小船
求    vc'qid(求)= vc'($cvca:寻求)+ qid('求'的拟音)= vc'qid(求)
剑    pjim(剑)=    p( 武器分类 )+ jim('剑'的拟音)=    pjim(剑)//一种双刃的兵器
    字面含义:标记小舟以寻求剑

刻    vw'ke(刻)= vw'($wvwa:标记)+ ke('刻'的拟音)= vw'ke(刻)
舟    sv'z8(舟)= sv'(' svsa:变化)+ z8('舟'的拟音)= sv'z8(舟)
求    vc'qid(求)= vc'($cvca:寻求)+ qid('求'的拟音)= vc'qid(求)
剑    kv'jim(剑)= kv'(' kvka:恒定)+ jim('剑'的拟音)= kv'jim(剑)
    字面含义:在变化的事物上做标记来寻求静止的东西//抽象版注解

掩    uz'yan(掩)= uz'($zuzv:遮挡)+ yan(' 掩'的拟音 )= uz'yan(掩)
耳    gi'&φ(耳)= qi'(' gigu:耳朵)+ &φ(' 耳'的拟音 )= gi'&φ(耳)
盗    $vdab(盗)= $(空态动词头缀 )+ vdab(拟音借字'盗')= $vdab(盗)//拟音借字转动词
铃    glig(铃)=    g( 乐器分类 )+ lig(' 铃'的拟音 )=    glig(铃)
    字面含义:遮挡着耳朵偷铃铛

自    *uzi(自)=    *u(lilulu:他自己)+ zi('自'的拟音)=    *uzi(自)
欺    ubw'qi(欺)= ubw'($buwo:欺骗 )+ qi('欺'的拟音)= ubw'qi(欺)
欺    ubw'qi(欺)= ubw'($buwo:欺骗 )+ qi('欺'的拟音)= ubw'qi(欺)
人    v!φen(人)=    v!(    fuvo:其他人)+ φen('人'的拟音)=    v!φen(人)
    字面含义:欺骗自己来欺骗其他人

愚    xcyyv(愚)= xcy(xicy:缺心眼的)+ yv('愚'的拟音)= xcyyv(愚)
公    p8'gog(公)=    p8'(paou:老大爷 )+ gog('公'的拟音)= p8'gog(公)
移    vsv'yi(移)= vsv'($svvv:    移动 )+ yi('移'的拟音)= vsv'yi(移)
山    td'san(山)=    td'(tudo:    山    )+ san('山'的拟音)= td'san(山)
    字面含义:缺心眼的老大爷要移动一座山

亡    uc'wag(亡)=    uc'($cuv:失去)+ wag('亡'的拟音)= uc'wag(亡)
羊    xyag(羊)=    x( 生物分类 )+ yag('羊'的拟音)=    xyag(羊)
补    vl'bu(补)=    vl'($lvla:补全)+ bu('补'的拟音)=    vl'bu(补)
牢    tlao(牢)=    t( 建筑分类 )+ lao('牢'的拟音)=    tlao(牢)
    字面含义:失去羊后再来修补关羊的建筑

鹤    xhe(鹤)=    x( 生物分类 )+ he('鹤'的拟音)=    xhe(鹤)//拟音借字
立    ar'li(立)= ar'($raro:站立)+ li('立'的拟音)= ar'li(立)
鸡    txji(鸡)=    tx( 鸟类分类 )+ ji('鸡'的拟音)=    txji(鸡)//拟音借词
群    rv'qvn(群)= rv'(' rvru:群体)+ qvn('群'的拟音)= rv'qvn(群)
    字面含义:鹤站在鸡群里

缘    ut'yum(缘)= ut'($tutv:攀爬)+ yum('缘'的拟音)= ut'yum(缘)
木    tr'mu(木)= tr'('tairo:高木)+ mu('木'的拟音)= tr'mu(木)
求    vc'qid(求)= vc'($cvca:寻求)+ qid('求'的拟音)= vc'qid(求)
鱼    sxyv(鱼)=    sx( 水灵分类 )+ yv('鱼'的拟音)=    sxyv(鱼)
    字面含义:爬到树上去寻求鱼

守    ug's8(守)= ug'($gugv:在旁)+ s8('守'的拟音)= ug's8(守)
株    tr'zu(株)= tr'('tairo:高木)+ zu('株'的拟音)= tr'zu(株)
待    aφ'd5(待)= aφ'($φaφo:等待)+ d5('待'的拟音)= aφ'd5(待)
兔    dxtu(兔)=    dx( 地灵分类 )+ tu('兔'的拟音)=    dxtu(兔)
    字面含义:守在树的旁边等待兔子

沉    asd'cen(沉)= asd'($sadv:下沉)+ cen('沉'的拟音)= asd'cen(沉)
鱼    xyv(鱼)=    x( 生物分类 )+ yv('鱼'的拟音)=    xyv(鱼)
落    atd'lo(落)= atd'($tadv:下落)+ lo('落'的拟音)=    atd'lo(落)
雁    xyan(雁)=    x( 生物分类 )+ yan('雁'的拟音)=    xyan(雁)
    字面含义:鱼都不会游泳了 雁都不会飞了

<!-- Page 113 -->

$$ \begin{aligned}&\mathrm{vz'bi(闭)=vz'(\zvza:关闭)+bi('闭'的拟音)=vz'bi(闭)}\\&\mathrm{zy'yue(月)=zy'(\text{zayo:月亮)+yue('月'的拟音)=zy'yue(月)}\\&\mathrm{az'xid(羞)=az'(\zazo:隐藏)+xid('羞'的拟音)=az'xid(羞)}\\&\mathrm{rh9(花)=r(植物分类)+h9('花'的拟音)=rh9(花)}\\&\mathrm{字面含义:月亮都关闭了~花都隐藏了}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{8xjig(惊)=8x(ouxy:紧张的)+jig('惊'的拟音)=8xjig(惊)}\\&\mathrm{pgog(弓)=p(武器分类)+gog('弓'的拟音)=pgog(弓)}\\&\mathrm{\&>zi(之)=&\mathrm{>(通用形容词分类)+zi('之'的拟音)=&\mathrm{>zi(之)}}\\&\mathrm{txnib(鸟)=tx(鸟类分类)+nib('鸟'的拟音)=txnib(鸟)}\\&\mathrm{字面含义:紧张弓箭的鸟}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{uc'sag}(\text{丧})=\mathrm{uc}'(\cucv:\text{失去})+\mathrm{sag}('\text{丧}'\text{的拟音})=\mathrm{uc}'\mathrm{sag}(\text{丧})\\&\mathrm{zv}'\mathrm{jia}(\text{家})=\mathrm{zv}'(\mathrm{zvvv}:\text{家})+\mathrm{jia}('\text{家}'\text{的拟音})=\mathrm{zv}'\mathrm{jia}(\text{家})\\&\text{之}\quad\text{>zi}(\text{之})=\quad\text{>(通用形容词分类)}+\quad\mathrm{zi}('\text{之}'\text{的拟音})=\quad\text{>zi}(\text{之})\\&\text{犬}\quad\mathrm{xqum}(\text{犬})=\quad\mathrm{x}(\quad\text{生物分类}\quad)+\mathrm{qum}('\text{犬}'\text{的拟音})=\quad\mathrm{xqum}(\text{犬})\\&\text{字面含义:失去了恒定位置的狗}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{uq'18(漏)=uq'(\quqv:透过)+18('漏'的拟音)=uq'18(漏)}\\&\mathrm{hr'wag(网)=hr'(\mathrm{hurv:网络})+wag('网'的拟音)=hr'wag(网)}\\&\mathrm{\&>zi(之)=~\&>(通用形容词分类)+zi('之'的拟音)=~\&>zi(之)}\\&\mathrm{sxyv(鱼)=sx(\mathrm{水灵分类})+yv('鱼'的拟音)=sxyv(鱼)}\\&\mathrm{字面含义:透过鱼网的鱼}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{ndpg'nan(南)=dpg'(dapga:南方)+nan('南'的拟音)=dpg'nan(南)}\\&\mathrm{adl'yan(辕)=adl'(dal\varphi:行驶)+yan('辕'的拟音)=adl'yan(辕)}\\&\mathrm{dmg'b3(北)=dmg'(damga:北方)+b3('北'的拟音)=dmg'b3(北)}\\&\mathrm{adl'ze(辙)=adl'(dal\varphi:行驶)+ze('辙'的拟音)=adl'ze(辙)}\\&\mathrm{字面含义:先向南行驶而后又向北行驶}\end{aligned} $$

 $$ \begin{aligned}&\mathrm{ub'b3(背)=ub'(\bubv:逆)+b3('背'的拟音)=ub'b3(背)}\\&\mathrm{d\varphi'd2(道)=d\varphi'(\mathrm{d\varphi:道路)+d2('道'的拟音)=d\varphi'd2(道)}\\&\mathrm{\&<&\varphi(而)=~\&<(通用副词分类)+~\&\varphi('而'的拟音)=~\&<&\varphi(而)}\\&\mathrm{ap5'ci(驰)=ap5'(\mathrm{\pai:奔跑)+ci('驰'的拟音)=ap5'ci(驰)}\end{aligned} $$

字面含义:逆着道路奔跑

<table><tr><td>一</td><td>1ryi(一)=</td><td>1r(iary:一片的)+</td><td>yi(&#x27;一&#x27;的拟音)=</td><td>1ryi(一)</td></tr><tr><td>叶</td><td>rye(叶)=</td><td>r(植物分类)+</td><td>ye(&#x27;叶&#x27;的拟音)=</td><td>rye(叶)</td></tr><tr><td>障</td><td>uz&#x27;zag(障)=</td><td>uz&#x27;($zuzv:遮挡)+</td><td>zag(&#x27;障&#x27;的拟音)=</td><td>uz&#x27;zag(障)</td></tr><tr><td>目</td><td>qi&#x27;mu(目)=</td><td>qi&#x27;(qiqu:眼睛)+</td><td>mu(&#x27;目&#x27;的拟音)=</td><td>qi&#x27;mu(目)</td></tr></table>

字面含义：一片叶子遮挡住眼睛
