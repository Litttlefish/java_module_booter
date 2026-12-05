# Java Module Booter

一个（自用为主）的Dll模块注入器，基于Java Native Agent，可调各模块注入前的等待时长。

## 用法

在jvm参数里按照格式添加如下内容即可：

```text
 -agentpath:<本模块路径>=<模块路径1>@[等待时间1];<模块路径2>@[等待时间2];...
```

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
-agentpath:C:\tools\booter.dll="C:\Program Files\SomeMod\hook.dll"@1500
```

说明：SKIF 后无需等待时间，模块将尝试启动 Special K 的全局注入器；可与普通模块混用。

- 负数等待时间：排除某个模块（临时禁用）

```text
-agentpath:C:\tools\java_module_booter.dll=C:\mods\overlay.dll;C:\mods\fps_unlock.dll@-0;C:\mods\logger.dll@10000
```

说明：`fps_unlock.dll` 等待时间为负数(-0也算)，本次启动不会被注入，方便临时禁用而无需删除配置。

## 注意事项

由于众所周知的Java字符串格式问题，在添加路径时请不要包含英文分号、`@`和非英文字符。

复制路径时请注意不要复制不可见控制符（尤其是从属性->安全处复制时）。
