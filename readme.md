# Java Module Booter

一个（自用为主）的Dll模块注入器，基于Java Native Agent，可调各模块注入前的等待时长。

## 用法

在jvm参数里按照格式添加如下内容即可：

```text
 -agentpath:<本模块路径>=<模块路径1>@[等待时间1];<模块路径2>@[等待时间2];...
```

## 执行顺序

理解下面两点，才能正确写出多模块配置：

1. 不写等待时间的模块（无 @）是同步阻塞加载，在 JVM 初始化前、按其在参数中出现的顺序依次 LoadLibrary 完成。即使它写在带 @ 的模块后面，也会先于这些模块被加载。

2. 带等待时间的模块（有 @）是各自独立的异步线程，在 Agent_OnLoad 返回后由 JVM 继续初始化，各线程 sleep 指定的毫秒数后加载。多个 @delay 是并行等待，不是串行。

如a@1000;b@1000 将会几乎同时加载，而不是 a 加载完再等 b。

因此 a.dll@5000;b.dll 的实际执行顺序是：先同步加载 b.dll，再在 5 秒后加载 a.dll，与书写顺序相反。

@0 表示在 JVM 初始化后异步立即注入（仍然走 spawn 线程，只是不 sleep）；而"不加 @"是在 JVM 初始化前同步阻塞加载，两者是不同机制，@0 并非"比无 @ 更早"。

## 语法解释

-agentpath: JVM参数

本模块路径：本模块所在绝对路径

模块路径：

模块路径为绝对路径，包含空格时需要用英文引号包裹

特别的，当模块路径输入SKIF时，模块将尝试启动Special K的全局注入器，此时不用写等待时间。

等待时间：

单位为ms，无单位整数。

如果需要排除模块，将等待时间设置为负数即可（立刻加载的模块，如0ms也可以改成-0ms以临时禁用）。

如果需要比立刻注入还要早的加载，可不加等待时间，此时模块加载将在jvm初始化前阻塞式完成。

用例：

以下用例均假设本模块位于 `C:\tools\java_module_booter.dll`。

- 基础用法：注入单个模块并设置等待时间

```text
-agentpath:C:\tools\java_module_booter.dll=C:\mods\overlay.dll@3000
```

说明：JVM 启动后延迟 3000ms（3秒）注入 `overlay.dll`。

- 注入多个模块，各自不同的等待时间

```text
-agentpath:C:\tools\java_module_booter.dll=C:\mods\overlay.dll;C:\mods\fps_unlock.dll@0;C:\mods\logger.dll@10000
```

说明：

`overlay.dll`：JVM初始化前注入

`fps_unlock.dll`：JVM初始后立即注入

`logger.dll`：10秒后注入

- 路径包含空格：使用英文引号包裹

```text
-agentpath:C:\tools\booter.dll="C:\Program Files\SomeMod\hook.dll"@1500
```

- SKIF：启动 Special K 全局注入器

```text
-agentpath:C:\tools\booter.dll=SKIF;C:\mods\logger.dll@10000
```

说明：SKIF 后无需等待时间，模块将尝试启动 Special K 的全局注入器；可与普通模块混用。

`-SKIF`：静默跳过 SKIF 启动，便于临时禁用而无需删除配置。其后的等待时间同样被忽略。

以上两个特殊值均为*区分大小写*的精确匹配，写成 `skif` 会被当作普通模块路径处理并加载失败。

- 负数等待时间：排除某个模块（临时禁用）

```text
-agentpath:C:\tools\java_module_booter.dll=C:\mods\overlay.dll;C:\mods\fps_unlock.dll@-0;C:\mods\logger.dll@10000
```

说明：`fps_unlock.dll` 等待时间为负数(-0也算)，本次启动不会被注入，方便临时禁用而无需删除配置。

## 注意事项

由于众所周知的Java字符串格式问题，在添加路径时请不要包含英文分号、`@`和非英文字符。

复制路径时请注意不要复制不可见控制符（尤其是从属性->安全处复制时）。
