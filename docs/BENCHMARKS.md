# beonux-settings · measurements

`make bench` measures how long the core takes from the last letter of a question to the list, and fails above 1.6 ms, a tenth of one picture on a 60 Hz screen.

| Question | Time | Environment |
| :--- | ---: | :--- |
| w | 0.3 ms | Ryzen AI 9 HX 370, 31 December 2026 |
| wi-fi | 0.4 ms | The same |
| how do I make the letters larger | 0.3 ms | The same |

These are the mean of 200 searches each, with other work on the computer. Drawing the list comes on top.

How long the window takes to open is not published. To measure it, start the app on the image, once after a restart and once again, and take the time until the first page can be used. Note the commit with `git rev-parse HEAD` and the computer.
