# Terminal Here(th.exe)

When you type "`th`" in the Explorer address bar, depending on your Windows Terminal settings, Explorer will open either "Console Host" or "Terminal" with the current path set as the working directory.

Until around September 2025, simply typing "`cmd`" in the address bar performed this action.  
However, starting around October, this stopped working.  
Instead, you must now type "`cmd.exe`" or "`cmd .`" for the current directory to be set.  
(I suspect someone in Redmond wrote a hook to give "`cmd`" special treatment, but that processing had side effects.)

You can open it without using the mouse with `M-D th Enter`.  
Of course, you can also achieve this by right-clicking to display the menu and selecting "Open in Terminal".

Since th.exe is short and placing it in the path might cause side effects, and `ShellExecute` also references the `App Paths` setting, it's safer to configure it in the registry's `App Paths` rather than the path itself.

```
Windows Registry Editor Version 5.00

[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\App Paths\th.exe]
@="C:\\th\\th.exe"
"Path"="C:\\th"
```

Set `C:\\th` to the path where `th.exe` is located.  
Only attempt registry editing if you fully understand the risks involved.  
When editing in the Registry Editor, there is no need to escape the `\` character (i.e., use `\\`).

---

Explorer のアドレスバーに「`th`」と入力した際に、Windows のターミナルの設定に応じて、Explorer で開いているパスをカレントディレクトリにして「コンソール ホスト」もしくは「ターミナル」を開きます。

2025 年 9 月ころまでは、アドレスバーに「`cmd`」と入力するだけで上記の動作ができていたのが、10 月頃からはできなくなってしまい、代わりに「`cmd.exe`」や「`cmd .`」と入力しなければカレントディレクトリが設定されなくなりました。  
（レドモンドの誰かが「`cmd`」を特別扱いしフックを書いたがその処理に副作用があったのではないかと思っています）

`M-D th Enter` でマウスを使わずに開くことができます。  
もちろん、右クリックでメニューを表示し「ターミナルを開く」でも実現できます。

th.exe は文字数が少なくパスに配置してしまうと副作用があるかもしれないのと、`ShellExecute` はレジストリの `App Paths` の設定も参照するため、パスではなく `App Paths` に設定する方が無難です。

```
Windows Registry Editor Version 5.00

[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\App Paths\th.exe]
@="C:\\th\\th.exe"
"Path"="C:\\th"
```

`C:\\th` は `th.exe` を配置したパスを設定してください。  
レジストリの編集は危険性を理解できる方のみ実施してください。  
レジストリエディタで編集する場合「`\`」はエスケープ（「`\\`」）する必要はありません。