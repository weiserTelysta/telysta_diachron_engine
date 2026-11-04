# Debian 13 / KDE Plasma 内屏 165 Hz 排查与临时修复记录

> **状态：实验阶段，尚未持久化。**
>
> 当前已经在 **Hybrid 模式 + AMD iGPU 直连内屏** 下成功识别并切换到 **2560×1600 @ 165 Hz**，目前正在观察稳定性。  
> `drm.edid_firmware=...` 仍是本次启动时在 GRUB 中临时加入的参数，尚未写入 `/etc/default/grub`。

## 1. 环境

- 系统：Debian 13 (Trixie)
- 桌面：KDE Plasma / Wayland
- 当前内核：`6.12.111+deb13-amd64`
- 旧内核：`6.12.107+deb13-amd64`
- 核显：AMD Cezanne / Radeon Vega
- 独显：NVIDIA GeForce RTX 3050 Ti Laptop GPU
- NVIDIA 驱动：`550.163.01`
- 面板：
  - Manufacturer：`CSO`
  - Model：`5632`
  - 字符串：`CSOT T3`
  - Panel ID：`MNG007DA1-1`
  - 原生分辨率：`2560×1600`
  - 目标刷新率：`165 Hz`

机器支持 BIOS 中切换：

- Hybrid：AMD iGPU 负责内屏扫描输出，NVIDIA 可用于渲染/计算
- dGPU Only：NVIDIA 直接驱动内屏

---

## 2. 最初的问题

在正常的 **Hybrid 模式** 下，KDE 只能看到：

```text
2560x1600@60
```

执行：

```bash
kscreen-doctor -o
```

没有 165 Hz。

检查 AMD eDP 的 EDID：

```bash
wc -c /sys/class/drm/card0-eDP-1/edid
```

得到：

```text
256 /sys/class/drm/card0-eDP-1/edid
```

进一步使用：

```bash
edid-decode /sys/class/drm/card0-eDP-1/edid
```

可看到：

- EDID 1.4
- 面板为 `CSO 5632`
- `MNG007DA1-1`
- 10-bit
- DisplayPort
- 60 Hz 的详细时序存在
- Range Limits 声明垂直刷新率范围 `60–165 Hz`
- CTA 中 AMD Vendor Block 也声明 `Maximum Refresh Rate: 165 Hz`

但 **没有 165 Hz 对应的详细 timing**。

也就是说：

> 系统知道这块屏幕“允许最高 165 Hz”，但实际拿到的 EDID 中没有完整的 165 Hz 显示时序，因此 DRM/KWin 只能创建 60 Hz 模式。

---

## 3. 第一次尝试：dGPU Only

为了判断是不是 AMD Hybrid 路径的问题，将 BIOS 切换到 **dGPU Only**。

### 3.1 首次 dGPU 启动异常

一开始 NVIDIA DRM KMS 为：

```text
modeset=N
fbdev=N
```

dGPU Only 启动曾出现卡在启动过程的情况。

随后创建：

```text
/etc/modprobe.d/nvidia-kms.conf
```

内容：

```conf
options nvidia_drm modeset=1 fbdev=1
```

并执行：

```bash
sudo update-initramfs -u
sudo reboot
```

之后验证：

```bash
sudo cat /sys/module/nvidia_drm/parameters/modeset
sudo cat /sys/module/nvidia_drm/parameters/fbdev
```

得到：

```text
Y
Y
```

这之后 dGPU Only 可以正常进入 KDE。

### 3.2 dGPU Only 能看到 165 Hz

此时：

```bash
kscreen-doctor -o
```

已经能看到：

```text
2560x1600@60
2560x1600@165
```

`nvidia-smi` 中：

```text
Disp.A On
```

说明 NVIDIA 已经直接驱动显示设备。

### 3.3 但切换 165 Hz 后画面异常

尝试切换：

```bash
kscreen-doctor output.1.mode.2
```

后，屏幕出现：

- 大面积发白 / 灰白
- 桌面和任务栏仍隐约可见
- KDE 的显示模式确认倒计时结束后自动回退到 60 Hz

因此：

> NVIDIA 驱动虽然暴露了 165 Hz 模式，但该模式在当前 NVIDIA 550 + dGPU + Wayland/DRM 路径下无法正确输出。

---

## 4. NVIDIA 550 DRM 异常

在 dGPU Only / Wayland 期间的内核日志中，多次出现：

```text
WARNING:
nv_drm_revoke_modeset_permission
nvidia-drm-drv.c:1220
```

调用栈涉及：

```text
drm_file_free
drm_release
nv_drm_master_drop
drm_dropmaster_ioctl
```

并且触发者包括：

```text
kwin_wayland
plymouthd
```

也就是说 NVIDIA DRM 在：

- KDE/Wayland 使用 DRM
- DRM master 释放
- 图形会话退出
- Plymouth 接管/释放显示

这些环节都出现了异常 warning。

曾有一次重启时长时间停在 Plymouth，看起来像“卡死后自动重启”。

事后检查上一轮 journal 发现：

```text
reboot.target has 'start' job queued
```

并且后面仍有：

```text
systemd-shutdown: Syncing filesystems and block devices.
systemd-shutdown: Sending SIGTERM to remaining processes...
```

因此这次并不是已证实的 kernel panic / 硬件突然掉电，而是：

> 系统已经进入 reboot 流程，但 NVIDIA DRM 的显示控制权交接出现异常，使重启过程表现得很糟糕。

同时检查：

```bash
sudo ls -la /sys/fs/pstore/
```

为空。

日志中也没有发现明确的：

```text
Kernel panic
NVRM: Xid
GPU has fallen off the bus
```

---

## 5. 回退到稳定基线

停止继续测试 NVIDIA dGPU 165 Hz。

恢复：

- BIOS：Hybrid
- NVIDIA DRM：
  - `modeset=N`
  - `fbdev=N`

撤销测试配置后：

```bash
sudo cat /sys/module/nvidia_drm/parameters/modeset
sudo cat /sys/module/nvidia_drm/parameters/fbdev
```

得到：

```text
N
N
```

同时内核升级为：

```text
6.12.111+deb13-amd64
```

NVIDIA DKMS 正常：

```bash
sudo dkms status
```

结果：

```text
nvidia-current/550.163.01, 6.12.107+deb13-amd64, x86_64: installed
nvidia-current/550.163.01, 6.12.111+deb13-amd64, x86_64: installed
```

`nvidia-smi` 正常，但：

```text
Disp.A Off
```

这是 Hybrid 下的预期行为，因为 AMD 负责内屏扫描输出。

---

## 6. 更新内核没有解决 Hybrid 60 Hz

升级：

```text
6.12.107 → 6.12.111
```

后重新检查：

```bash
kscreen-doctor -o
wc -c /sys/class/drm/card0-eDP-1/edid
```

结果仍然是：

```text
2560x1600@60
256 bytes EDID
```

因此：

> 问题并不是简单由旧的 6.12.107 内核导致。

---

## 7. 进一步确认：AMD 拿到的是不完整 EDID

检查 Xorg 日志：

```bash
grep -Ei 'EDID|2560x1600|165|MNG007|CSOT' \
    /var/log/Xorg.0.log /var/log/Xorg.0.log.old 2>/dev/null
```

关键结果：

```text
AMDGPU(0): EDID Version: 1.4
AMDGPU(0): Ranges: V min: 60 V max: 165 Hz
AMDGPU(0): CSOT T3
AMDGPU(0): MNG007DA1-1
AMDGPU(0): Number of EDID sections to follow: 1
AMDGPU(0): Modeline "2560x1600"x60.0 ...
```

这与 `/sys/class/drm/card0-eDP-1/edid` 的 256 bytes 完全对应：

```text
128 bytes Base EDID
+
128 bytes CTA extension
=
256 bytes
```

但同型号面板的完整信息还应有第三个：

```text
DisplayID Extension Block
```

其中包含 165 Hz 的详细时序。

---

## 8. 构造完整 384-byte EDID

保留机器当前实际读取到的前 256 bytes，仅：

1. 将 Base EDID 的 extension count 从 1 改为 2
2. 重新计算 Base block checksum
3. 追加与 `MNG007DA1-1` 对应的第三块 DisplayID
4. 对全部 3 个 128-byte block 做 checksum 验证

生成：

```text
~/MNG007DA1-1-full.bin
```

最终：

```bash
wc -c ~/MNG007DA1-1-full.bin
```

结果：

```text
384 /home/weiser/MNG007DA1-1-full.bin
```

`edid-decode` 可以正常解析：

```text
Block 0, Base EDID
Manufacturer: CSO
Model: 5632
MNG007DA1-1
Extension blocks: 2
```

原来的 60 Hz timing：

```text
2560x1600 60.007981 Hz
Pixel clock 282.700 MHz
Hfront 48 Hsync 32 Hback 80
Vfront 3 Vsync 6 Vback 123
```

第三个 DisplayID block 中出现：

```text
2560x1600 165.018764 Hz
Pixel clock 777.410000 MHz
Hfront 48 Hsync 32 Hback 80
Vfront 3 Vsync 6 Vback 123
```

因此完整 EDID 中已经拥有真正的 165 Hz detailed timing。

---

## 9. 尝试运行时 debugfs EDID override

尝试查找：

```bash
sudo find /sys/kernel/debug/dri/0 -maxdepth 2 \
  \( -name edid_override -o -name trigger_hotplug \) -print
```

没有任何输出。

因此当前 amdgpu / Debian 6.12.111 没有提供可直接使用的：

```text
edid_override
trigger_hotplug
```

运行时临时注入路线无法使用。

于是改用内核提供的：

```text
drm.edid_firmware=
```

---

## 10. 第一次 firmware EDID override 失败

将 EDID 放到：

```text
/lib/firmware/edid/MNG007DA1-1-full.bin
```

并在 GRUB 中临时加入：

```text
drm.edid_firmware=eDP-1:edid/MNG007DA1-1-full.bin
```

启动后：

```bash
cat /proc/cmdline
```

确认参数确实进入了 kernel cmdline。

但是：

```bash
wc -c /sys/class/drm/card0-eDP-1/edid
```

仍为：

```text
256
```

`kscreen-doctor -o` 仍只有 60 Hz。

### 10.1 dmesg 给出关键原因

执行：

```bash
sudo dmesg | grep -Ei 'edid|firmware|MNG007DA1'
```

出现：

```text
amdgpu ... firmware: failed to load edid/MNG007DA1-1-full.bin (-2)
Direct firmware load for edid/MNG007DA1-1-full.bin failed with error -2
[drm] *ERROR* Requesting EDID firmware "edid/MNG007DA1-1-full.bin" failed (err=-2)
```

其中：

```text
-2 = ENOENT
```

也就是说：

> amdgpu 在早期初始化时请求 EDID firmware，但当时 initramfs 中没有这个文件。

检查：

```bash
sudo lsinitramfs /boot/initrd.img-$(uname -r) | grep 'MNG007DA1'
```

没有输出，证实 EDID 并未进入 initramfs。

---

## 11. 一个非常重要的额外线索

在 EDID firmware 加载失败以后，dmesg 还出现：

```text
EDID block 2 (tag 0x70) checksum is invalid, remainder is 130
```

由于自定义 firmware 在此之前已经明确加载失败，因此这条报错并不是来自构造的 `MNG007DA1-1-full.bin`。

这说明 amdgpu 随后回退读取实体屏幕 EDID 时：

- 能够触及第三块 EDID / DisplayID
- 但第三块 checksum 无效
- 因此 DRM 最终没有接受该块

这与系统最后只暴露 256 bytes EDID 的现象非常吻合。

因此目前最合理的根因判断是：

> **该机器在 AMD Hybrid eDP 路径下读取面板第三个 DisplayID block 时发生数据/校验异常，DRM 因 checksum 错误丢弃了这一 block。**
>
> 165 Hz 的详细 timing 恰好位于这个被丢弃的第三块中，因此 Linux 最终只留下 60 Hz。

---

## 12. 将自定义 EDID 加入 initramfs

创建：

```text
/etc/initramfs-tools/hooks/telysta-edid
```

内容：

```sh
#!/bin/sh

PREREQ=""

prereqs()
{
    echo "$PREREQ"
}

case "$1" in
    prereqs)
        prereqs
        exit 0
        ;;
esac

. /usr/share/initramfs-tools/hook-functions

add_firmware edid/MNG007DA1-1-full.bin
```

赋予执行权限：

```bash
sudo chmod 755 /etc/initramfs-tools/hooks/telysta-edid
```

重新生成 initramfs：

```bash
sudo update-initramfs -u -k 6.12.111+deb13-amd64
```

然后验证 EDID 已经被真正装进去：

```bash
sudo lsinitramfs /boot/initrd.img-6.12.111+deb13-amd64 | \
grep 'MNG007DA1-1-full.bin'
```

必须能看到类似：

```text
lib/firmware/edid/MNG007DA1-1-full.bin
```

---

## 13. 第二次临时 firmware EDID override：成功

本次仍然没有永久修改 GRUB。

在 GRUB 启动项按 `e`，临时向 kernel command line 添加：

```text
drm.edid_firmware=eDP-1:edid/MNG007DA1-1-full.bin
```

启动后：

```bash
cat /proc/cmdline
```

确认参数存在。

再次检查：

```bash
sudo dmesg | grep -Ei 'edid|MNG007DA1|firmware'
```

之前的：

```text
failed to load ... (-2)
Requesting EDID firmware ... failed
```

已经消失。

随后：

```bash
wc -c /sys/class/drm/card0-eDP-1/edid
```

第一次得到：

```text
384 /sys/class/drm/card0-eDP-1/edid
```

说明 override 已经真正生效。

---

## 14. KDE 成功识别 165 Hz

执行：

```bash
kscreen-doctor -o
```

出现：

```text
1:2560x1600@165!
2:2560x1600@60*
```

以及一系列由 165 Hz timing 派生出的缩放分辨率模式。

此时：

- `!`：165 Hz 是 EDID 中的 preferred mode
- `*`：当前仍然运行在 60 Hz

之后通过 KDE：

```text
系统设置
→ 显示与监视器
→ 显示配置
→ 刷新率 165 Hz
```

切换到：

```text
2560×1600 @ 165 Hz
```

目前画面正常，没有出现之前 NVIDIA dGPU Only 下的发白问题。

---

# 15. 当前状态

当前已经实现：

```text
Hybrid
   │
   ├─ AMD Cezanne
   │     └─ eDP 内屏扫描输出
   │          └─ 2560×1600 @ 165 Hz
   │
   └─ NVIDIA RTX 3050 Ti
         └─ 保留作为高性能渲染 / CUDA GPU
```

当前关键状态：

```text
Kernel        6.12.111+deb13-amd64
GPU Mode      Hybrid
Panel         MNG007DA1-1
EDID          384 bytes
Resolution    2560×1600
Refresh Rate  165 Hz
NVIDIA DRM    modeset=N / fbdev=N
```

---

# 16. 目前还没有做的事情

**尚未持久化。**

目前 kernel parameter 是从 GRUB 编辑界面临时加入的：

```text
drm.edid_firmware=eDP-1:edid/MNG007DA1-1-full.bin
```

也就是说，下次正常启动如果不再次手工添加，它不会自动生效。

目前先观察稳定性，重点测试：

- 长时间 165 Hz 桌面使用
- 浏览器 / 视频播放
- GPU 加速程序
- 锁屏 → 解锁
- 屏幕关闭 → 唤醒
- Suspend → Resume
- 接电 / 电池状态
- KDE 会话退出
- 正常 reboot / shutdown
- 是否出现：
  - 闪屏
  - 白屏
  - 黑屏
  - 花屏
  - eDP link 重训练失败
  - KWin 卡死
  - amdgpu 错误

建议观察期间：

```bash
sudo journalctl -k -b | grep -Ei \
'amdgpu|drm|edid|display|link|dpcd|timeout|fail|error'
```

---

# 17. 若实验通过，准备进行的持久化

> **以下步骤目前尚未执行。**

编辑：

```bash
sudoedit /etc/default/grub
```

例如将：

```conf
GRUB_CMDLINE_LINUX_DEFAULT="quiet splash"
```

改为：

```conf
GRUB_CMDLINE_LINUX_DEFAULT="quiet splash drm.edid_firmware=eDP-1:edid/MNG007DA1-1-full.bin"
```

然后：

```bash
sudo update-grub
```

保留：

```text
/etc/initramfs-tools/hooks/telysta-edid
```

以及：

```text
/lib/firmware/edid/MNG007DA1-1-full.bin
```

这样以后更新内核、重新生成 initramfs 时，hook 会继续将 EDID firmware 加入 initramfs。

---

# 18. 持久化后的最终验证计划

持久化后重启，执行：

```bash
cat /proc/cmdline
```

确认：

```text
drm.edid_firmware=eDP-1:edid/MNG007DA1-1-full.bin
```

检查：

```bash
wc -c /sys/class/drm/card0-eDP-1/edid
```

应为：

```text
384
```

检查：

```bash
kscreen-doctor -o
```

目标：

```text
2560x1600@165*!
2560x1600@60
```

检查 NVIDIA：

```bash
sudo cat /sys/module/nvidia_drm/parameters/modeset
sudo cat /sys/module/nvidia_drm/parameters/fbdev
```

目标：

```text
N
N
```

检查启动日志：

```bash
sudo dmesg | grep -Ei 'edid|MNG007DA1|firmware'
```

不应再出现：

```text
failed to load ... (-2)
Requesting EDID firmware ... failed
```

---

# 19. 回滚方法

如果后续出现显示异常，最简单的回滚方式是：

1. 不再给 kernel 添加：

```text
drm.edid_firmware=eDP-1:edid/MNG007DA1-1-full.bin
```

2. 如果已经持久化，则从 `/etc/default/grub` 删除该参数：

```bash
sudoedit /etc/default/grub
sudo update-grub
```

3. 切回：

```text
Hybrid + 原始 60 Hz
```

自定义 EDID 文件与 initramfs hook 本身不会主动改变显示，真正启用 override 的是：

```text
drm.edid_firmware=...
```

因此回滚比较简单。

---

# 20. 本次排查中排除或弱化的假设

### “KDE 不支持 165 Hz”

排除。

KDE 在拿到完整 384-byte EDID 后立刻识别出 165 Hz。

### “Linux / AMD 完全不支持这块 165 Hz 屏”

基本排除。

AMD eDP 路径在完整 EDID override 后已经成功输出 165 Hz。

### “只是旧内核问题”

排除。

从 `6.12.107` 升到 `6.12.111` 后，原始 EDID 仍然只有 256 bytes。

### “NVIDIA dGPU Only 是最好的解决办法”

不成立。

NVIDIA 550 在 dGPU Only 下虽然可以识别 165 Hz，但实际切换后画面异常，并伴随大量 `nvidia_drm` warning。

### “显示面板硬件不支持 165 Hz”

目前证据不支持这一判断。

完整 EDID 含有明确的 165.018764 Hz timing，并且 AMD Hybrid 路径已经实际成功进入 165 Hz。

---

# 21. 当前结论

目前最符合全部现象的解释是：

```text
MNG007DA1-1 面板
        │
        ├─ Base EDID
        │      └─ 2560×1600 @ 60 Hz
        │
        ├─ CTA Extension
        │      └─ 声明刷新率范围最高 165 Hz
        │
        └─ DisplayID Extension
               └─ 2560×1600 @ 165 Hz detailed timing
```

在 AMD Hybrid 路径下，第三个 DisplayID block 被错误读取并产生 checksum error：

```text
EDID block 2 (tag 0x70) checksum is invalid
```

因此 DRM 丢弃这一 block，最终只向 KDE 暴露：

```text
256-byte EDID
2560×1600 @ 60 Hz
```

通过：

```text
完整 384-byte EDID
        +
initramfs firmware
        +
drm.edid_firmware=eDP-1:...
```

绕过了错误的实体 EDID block 读取结果。

现在：

```text
/sys/class/drm/card0-eDP-1/edid = 384 bytes
```

KDE 已识别：

```text
2560×1600 @ 165 Hz
```

并且已经实际切换成功。

**当前修复仍处于最终稳定性验证阶段，尚未写入 GRUB 进行永久化。**
