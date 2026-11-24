/
/
!
 
R
u
s
t
 
r
e
g
r
e
s
s
i
o
n
 
t
e
s
t
s
 
f
o
r
 
t
h
e
 
b
a
t
c
h
e
d
 
p
a
t
h
 
s
e
a
r
c
h
e
s
 
(
[
`
s
u
p
e
r
`
]
)
 
a
n
d
 
t
h
e
/
/
!
 
F
i
n
d
_
P
a
t
h
 
r
e
d
i
r
e
c
t
s
 
t
h
e
y
 
l
e
a
v
e
 
t
o
 
t
h
e
 
F
o
o
t
.
 
A
 
b
a
t
c
h
e
d
 
a
n
s
w
e
r
 
i
s
 
c
h
e
c
k
e
d
/
/
!
 
a
g
a
i
n
s
t
 
F
i
n
d
_
P
a
t
h
'
s
 
o
w
n
 
s
e
a
r
c
h
 
o
n
 
t
h
e
 
s
a
m
e
 
w
o
r
l
d
;
 
n
o
 
n
a
t
i
v
e
 
b
e
h
a
v
i
o
r
 
i
s
/
/
!
 
c
l
a
i
m
e
d
 
f
o
r
 
i
t
.
u
s
e
 
s
u
p
e
r
:
:
*
;
u
s
e
 
c
r
a
t
e
:
:
r
u
l
e
s
:
:
i
n
i
_
p
a
r
s
e
r
:
:
I
n
i
F
i
l
e
;
u
s
e
 
c
r
a
t
e
:
:
s
i
m
:
:
c
o
m
p
o
n
e
n
t
s
:
:
N
a
v
T
a
r
g
e
t
R
e
f
;
u
s
e
 
c
r
a
t
e
:
:
s
i
m
:
:
m
o
v
e
m
e
n
t
:
:
F
a
c
i
n
g
C
l
a
s
s
;
u
s
e
 
c
r
a
t
e
:
:
s
i
m
:
:
m
o
v
e
m
e
n
t
:
:
l
o
c
o
m
o
t
o
r
:
:
M
o
v
e
m
e
n
t
L
a
y
e
r
;
u
s
e
 
c
r
a
t
e
:
:
s
i
m
:
:
o
v
e
r
l
a
y
_
g
r
i
d
:
:
O
v
e
r
l
a
y
G
r
i
d
;
u
s
e
 
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
F
r
a
m
e
E
f
f
e
c
t
s
;
u
s
e
 
c
r
a
t
e
:
:
u
t
i
l
:
:
f
i
x
e
d
_
m
a
t
h
:
:
S
I
M
_
O
N
E
;
c
o
n
s
t
 
E
A
S
T
:
 
u
1
6
 
=
 
0
x
4
0
0
0
;
c
o
n
s
t
 
W
E
S
T
:
 
u
1
6
 
=
 
0
x
C
0
0
0
;
c
o
n
s
t
 
W
E
S
T
_
S
T
E
P
:
 
u
8
 
=
 
6
;
/
/
/
 
A
 
c
o
d
e
-
2
 
r
e
-
p
a
t
h
 
a
t
 
u
r
g
e
n
c
y
 
1
,
 
a
s
 
a
 
F
o
o
t
 
w
h
o
s
e
 
b
l
o
c
k
a
g
e
 
t
i
m
e
r
 
h
a
s
 
n
o
t
 
r
u
n
/
/
/
 
o
u
t
 
a
s
k
s
 
i
t
.
c
o
n
s
t
 
C
O
D
E
2
:
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
 
=
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
C
o
d
e
2
L
a
d
d
e
r
 
{
 
u
r
g
e
n
c
y
:
 
1
 
}
;
/
/
/
 
A
 
t
a
n
k
,
 
a
 
t
a
n
k
 
t
h
a
t
 
c
a
n
n
o
t
 
m
o
v
e
,
 
a
n
 
a
r
m
e
d
 
t
a
n
k
,
 
a
n
 
i
n
f
a
n
t
r
y
m
a
n
 
a
n
d
 
a
/
/
/
 
o
n
e
-
c
e
l
l
 
b
u
i
l
d
i
n
g
.
f
n
 
r
u
l
e
s
(
)
 
-
>
 
R
u
l
e
S
e
t
 
{
 
 
 
 
/
/
 
T
h
i
s
 
s
y
n
t
h
e
t
i
c
 
s
c
e
n
e
 
n
e
e
d
s
 
n
a
t
i
v
e
 
b
u
i
l
d
a
b
l
e
 
C
l
e
a
r
 
g
r
o
u
n
d
 
a
n
d
 
t
h
e
 
 
 
 
/
/
 
e
x
p
l
i
c
i
t
l
y
 
i
n
t
e
n
d
e
d
 
o
n
e
-
c
e
l
l
 
H
U
T
 
f
o
u
n
d
a
t
i
o
n
 
i
n
 
t
h
e
 
f
i
x
e
d
 
A
R
T
 
r
e
a
d
e
r
.
 
 
 
 
l
e
t
 
i
n
i
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
a
r
e
n
a
_
f
i
x
t
u
r
e
:
:
c
l
e
a
r
_
g
r
o
u
n
d
_
i
n
i
(
 
 
 
 
 
 
 
 
"
[
V
e
h
i
c
l
e
T
y
p
e
s
]
\
n
0
=
T
A
N
K
\
n
1
=
S
T
U
C
K
\
n
2
=
G
U
N
T
A
N
K
\
n
[
I
n
f
a
n
t
r
y
T
y
p
e
s
]
\
n
0
=
E
1
\
n
\
 
 
 
 
 
 
 
 
 
[
B
u
i
l
d
i
n
g
T
y
p
e
s
]
\
n
0
=
H
U
T
\
n
\
 
 
 
 
 
 
 
 
 
[
T
A
N
K
]
\
n
S
t
r
e
n
g
t
h
=
3
0
0
\
n
S
p
e
e
d
=
6
\
n
\
 
 
 
 
 
 
 
 
 
L
o
c
o
m
o
t
o
r
=
{
4
A
5
8
2
7
4
1
-
9
8
3
9
-
1
1
D
1
-
B
7
0
9
-
0
0
A
0
2
4
D
D
A
F
D
1
}
\
n
\
 
 
 
 
 
 
 
 
 
[
S
T
U
C
K
]
\
n
S
t
r
e
n
g
t
h
=
3
0
0
\
n
S
p
e
e
d
=
0
\
n
\
 
 
 
 
 
 
 
 
 
L
o
c
o
m
o
t
o
r
=
{
4
A
5
8
2
7
4
1
-
9
8
3
9
-
1
1
D
1
-
B
7
0
9
-
0
0
A
0
2
4
D
D
A
F
D
1
}
\
n
\
 
 
 
 
 
 
 
 
 
[
G
U
N
T
A
N
K
]
\
n
S
t
r
e
n
g
t
h
=
3
0
0
\
n
S
p
e
e
d
=
6
\
n
P
r
i
m
a
r
y
=
T
a
n
k
G
u
n
\
n
\
 
 
 
 
 
 
 
 
 
L
o
c
o
m
o
t
o
r
=
{
4
A
5
8
2
7
4
1
-
9
8
3
9
-
1
1
D
1
-
B
7
0
9
-
0
0
A
0
2
4
D
D
A
F
D
1
}
\
n
\
 
 
 
 
 
 
 
 
 
[
T
a
n
k
G
u
n
]
\
n
D
a
m
a
g
e
=
1
0
\
n
R
O
F
=
2
0
\
n
R
a
n
g
e
=
4
\
n
P
r
o
j
e
c
t
i
l
e
=
I
n
v
i
s
i
b
l
e
A
l
l
\
n
W
a
r
h
e
a
d
=
H
I
T
W
H
\
n
\
 
 
 
 
 
 
 
 
 
[
I
n
v
i
s
i
b
l
e
A
l
l
]
\
n
I
n
v
i
s
o
=
y
e
s
\
n
A
A
=
y
e
s
\
n
A
G
=
y
e
s
\
n
\
 
 
 
 
 
 
 
 
 
[
H
I
T
W
H
]
\
n
V
e
r
s
e
s
=
1
0
0
%
,
1
0
0
%
,
1
0
0
%
,
1
0
0
%
,
1
0
0
%
,
1
0
0
%
,
1
0
0
%
,
1
0
0
%
,
1
0
0
%
,
1
0
0
%
,
1
0
0
%
\
n
\
 
 
 
 
 
 
 
 
 
[
E
1
]
\
n
S
t
r
e
n
g
t
h
=
1
0
0
\
n
S
p
e
e
d
=
4
\
n
\
 
 
 
 
 
 
 
 
 
L
o
c
o
m
o
t
o
r
=
{
4
A
5
8
2
7
4
4
-
9
8
3
9
-
1
1
D
1
-
B
7
0
9
-
0
0
A
0
2
4
D
D
A
F
D
1
}
\
n
\
 
 
 
 
 
 
 
 
 
[
H
U
T
]
\
n
S
t
r
e
n
g
t
h
=
1
0
0
\
n
"
,
 
 
 
 
)
;
 
 
 
 
R
u
l
e
S
e
t
:
:
f
r
o
m
_
i
n
i
_
w
i
t
h
_
f
i
x
e
d
_
a
r
t
_
f
o
r
_
t
e
s
t
(
&
i
n
i
,
 
&
I
n
i
F
i
l
e
:
:
f
r
o
m
_
s
t
r
(
"
[
H
U
T
]
\
n
F
o
u
n
d
a
t
i
o
n
=
1
x
1
\
n
"
)
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
b
a
t
c
h
 
r
u
l
e
s
"
)
}
/
/
/
 
T
h
e
 
f
l
a
t
 
a
r
e
n
a
 
w
i
t
h
 
a
n
 
o
v
e
r
l
a
y
 
g
r
i
d
,
 
w
h
i
c
h
 
t
h
e
 
b
a
t
c
h
 
n
e
e
d
s
.
f
n
 
a
r
e
n
a
(
r
u
l
e
s
:
 
&
R
u
l
e
S
e
t
)
 
-
>
 
(
S
i
m
u
l
a
t
i
o
n
,
 
P
a
t
h
G
r
i
d
)
 
{
 
 
 
 
l
e
t
 
m
u
t
 
s
i
m
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
a
r
e
n
a
_
f
i
x
t
u
r
e
:
:
r
i
v
a
l
_
a
r
e
n
a
(
r
u
l
e
s
,
 
0
x
4
D
3
9
2
0
)
;
 
 
 
 
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
 
=
 
S
o
m
e
(
O
v
e
r
l
a
y
G
r
i
d
:
:
n
e
w
(
3
2
,
 
3
2
)
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
s
i
m
 
 
 
 
 
 
 
 
.
p
a
t
h
_
g
r
i
d
_
s
n
a
p
s
h
o
t
(
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
g
r
i
d
|
 
(
*
g
r
i
d
)
.
c
l
o
n
e
(
)
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
a
r
e
n
a
 
g
r
i
d
"
)
;
 
 
 
 
(
s
i
m
,
 
g
r
i
d
)
}
f
n
 
s
p
a
w
n
(
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
,
 
r
u
l
e
s
:
 
&
R
u
l
e
S
e
t
,
 
t
y
p
e
_
n
a
m
e
:
 
&
s
t
r
,
 
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
)
 
-
>
 
u
6
4
 
{
 
 
 
 
s
i
m
.
s
p
a
w
n
_
o
b
j
e
c
t
_
a
t
_
h
e
i
g
h
t
(
t
y
p
e
_
n
a
m
e
,
 
"
A
m
e
r
i
c
a
n
s
"
,
 
c
e
l
l
.
0
,
 
c
e
l
l
.
1
,
 
0
,
 
0
,
 
r
u
l
e
s
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
s
p
a
w
n
s
"
)
}
f
n
 
s
e
n
d
(
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
,
 
r
u
l
e
s
:
 
&
R
u
l
e
S
e
t
,
 
i
d
:
 
u
6
4
,
 
c
e
l
l
:
 
(
u
1
6
,
 
u
1
6
)
)
 
{
 
 
 
 
s
i
m
.
a
s
s
i
g
n
_
d
e
s
t
i
n
a
t
i
o
n
_
r
e
p
r
e
s
e
n
t
e
d
(
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
S
o
m
e
(
N
a
v
T
a
r
g
e
t
R
e
f
:
:
c
e
l
l
(
c
e
l
l
.
0
,
 
c
e
l
l
.
1
)
)
,
 
 
 
 
 
 
 
 
r
u
l
e
s
,
 
 
 
 
 
 
 
 
&
m
u
t
 
F
r
a
m
e
E
f
f
e
c
t
s
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
)
 
 
 
 
.
e
x
p
e
c
t
(
"
t
a
k
e
s
 
t
h
e
 
d
e
s
t
i
n
a
t
i
o
n
"
)
;
}
/
/
/
 
A
 
F
o
o
t
 
r
o
l
l
i
n
g
 
a
t
 
f
u
l
l
 
s
p
e
e
d
 
a
l
o
n
g
 
`
f
a
c
i
n
g
`
.
f
n
 
r
o
l
l
i
n
g
(
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
,
 
i
d
:
 
u
6
4
,
 
f
a
c
i
n
g
:
 
u
1
6
)
 
{
 
 
 
 
l
e
t
 
f
o
o
t
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
_
m
u
t
(
i
d
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
f
o
o
t
.
f
o
o
t
_
s
p
e
e
d
.
s
e
t
_
s
p
e
e
d
_
f
r
a
c
t
i
o
n
(
S
I
M
_
O
N
E
)
;
 
 
 
 
f
o
o
t
.
b
o
d
y
_
f
a
c
i
n
g
 
=
 
F
a
c
i
n
g
C
l
a
s
s
:
:
n
e
w
(
f
a
c
i
n
g
,
 
0
)
;
}
/
/
/
 
A
 
t
a
n
k
 
a
t
 
(
1
0
,
1
0
)
 
a
n
d
 
a
n
 
i
n
f
a
n
t
r
y
m
a
n
 
a
t
 
(
1
0
,
1
4
)
,
 
b
o
t
h
 
r
o
l
l
i
n
g
 
e
a
s
t
 
t
o
w
a
r
d
/
/
/
 
c
e
l
l
s
 
t
e
n
 
e
a
s
t
,
 
e
a
c
h
 
w
i
t
h
 
h
u
t
s
 
n
o
r
t
h
 
a
n
d
 
s
o
u
t
h
 
o
f
 
i
t
s
 
n
e
x
t
 
c
e
l
l
 
a
n
d
,
 
i
n
/
/
/
 
t
h
a
t
 
c
e
l
l
,
 
a
 
f
r
i
e
n
d
l
y
 
t
a
n
k
 
r
o
l
l
i
n
g
 
w
e
s
t
 
i
n
t
o
 
t
h
e
 
m
o
v
e
r
'
s
 
o
w
n
 
c
e
l
l
:
 
t
h
e
/
/
/
 
c
o
d
e
-
2
 
c
h
a
i
n
 
f
r
o
m
 
t
h
e
r
e
 
r
u
n
s
 
b
a
c
k
 
t
h
r
o
u
g
h
 
t
h
e
 
m
o
v
e
r
.
 
L
i
f
t
e
d
,
 
t
h
e
 
m
o
v
e
r
/
/
/
 
c
l
e
a
r
s
 
i
t
 
a
n
d
 
t
h
e
 
s
t
r
a
i
g
h
t
 
r
o
u
t
e
 
i
s
 
c
h
e
a
p
e
s
t
;
 
l
i
s
t
e
d
,
 
i
t
 
j
a
m
s
 
a
n
d
 
t
h
e
/
/
/
 
r
o
u
t
e
 
g
o
e
s
 
r
o
u
n
d
 
t
h
e
 
h
u
t
s
.
f
n
 
j
a
m
(
r
u
l
e
s
:
 
&
R
u
l
e
S
e
t
)
 
-
>
 
(
S
i
m
u
l
a
t
i
o
n
,
 
[
u
6
4
;
 
2
]
)
 
{
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
_
)
 
=
 
a
r
e
n
a
(
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
m
u
t
 
m
o
v
e
r
s
 
=
 
[
0
;
 
2
]
;
 
 
 
 
f
o
r
 
(
m
o
v
e
r
,
 
(
t
y
p
e
_
n
a
m
e
,
 
y
)
)
 
i
n
 
[
(
"
T
A
N
K
"
,
 
1
0
)
,
 
(
"
E
1
"
,
 
1
4
)
]
.
i
n
t
o
_
i
t
e
r
(
)
.
e
n
u
m
e
r
a
t
e
(
)
 
{
 
 
 
 
 
 
 
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
r
u
l
e
s
,
 
"
H
U
T
"
,
 
(
1
1
,
 
y
 
-
 
1
)
)
;
 
 
 
 
 
 
 
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
r
u
l
e
s
,
 
"
H
U
T
"
,
 
(
1
1
,
 
y
 
+
 
1
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
i
d
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
r
u
l
e
s
,
 
t
y
p
e
_
n
a
m
e
,
 
(
1
0
,
 
y
)
)
;
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
r
u
l
e
s
,
 
i
d
,
 
(
2
0
,
 
y
)
)
;
 
 
 
 
 
 
 
 
r
o
l
l
i
n
g
(
&
m
u
t
 
s
i
m
,
 
i
d
,
 
E
A
S
T
)
;
 
 
 
 
 
 
 
 
l
e
t
 
b
l
o
c
k
e
r
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
r
u
l
e
s
,
 
"
T
A
N
K
"
,
 
(
1
1
,
 
y
)
)
;
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
r
u
l
e
s
,
 
b
l
o
c
k
e
r
,
 
(
2
,
 
y
)
)
;
 
 
 
 
 
 
 
 
r
o
l
l
i
n
g
(
&
m
u
t
 
s
i
m
,
 
b
l
o
c
k
e
r
,
 
W
E
S
T
)
;
 
 
 
 
 
 
 
 
/
/
 
A
 
p
a
t
h
 
w
e
s
t
,
 
r
e
p
l
a
y
e
d
 
b
y
 
t
h
e
 
u
r
g
e
n
c
y
-
2
 
m
a
r
k
e
r
s
.
 
 
 
 
 
 
 
 
s
i
m
.
s
u
b
s
t
r
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
_
m
u
t
(
b
l
o
c
k
e
r
)
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
v
i
g
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
p
a
t
h
_
r
e
p
l
a
y
_
m
u
t
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
_
d
i
r
e
c
t
i
o
n
s
_
f
o
r
_
t
e
s
t
(
v
e
c
!
[
W
E
S
T
_
S
T
E
P
;
 
3
]
)
;
 
 
 
 
 
 
 
 
m
o
v
e
r
s
[
m
o
v
e
r
]
 
=
 
i
d
;
 
 
 
 
}
 
 
 
 
(
s
i
m
,
 
m
o
v
e
r
s
)
}
/
/
/
 
T
h
e
 
j
a
m
'
s
 
c
h
a
i
n
s
 
r
u
n
 
b
a
c
k
 
t
h
r
o
u
g
h
 
t
h
e
 
m
o
v
e
r
s
:
 
l
i
s
t
e
d
 
t
h
e
y
 
j
a
m
,
 
s
k
i
p
p
e
d
/
/
/
 
t
h
e
y
 
c
l
e
a
r
.
#
[
t
e
s
t
]
f
n
 
t
h
e
_
j
a
m
_
c
h
a
i
n
s
_
r
u
n
_
t
h
r
o
u
g
h
_
t
h
e
_
m
o
v
e
r
s
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
s
i
m
,
 
m
o
v
e
r
s
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
f
o
r
 
(
m
o
v
e
r
,
 
y
)
 
i
n
 
m
o
v
e
r
s
.
i
n
t
o
_
i
t
e
r
(
)
.
z
i
p
(
[
1
0
,
 
1
4
]
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
j
a
m
s
 
=
 
|
u
n
l
i
s
t
e
d
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
s
t
a
r
_
c
o
d
e
2
_
c
h
a
i
n
(
(
1
1
,
 
y
)
,
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
G
r
o
u
n
d
,
 
u
n
l
i
s
t
e
d
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
j
a
m
s
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
j
a
m
s
(
N
o
n
e
)
,
 
"
r
o
w
 
{
y
}
:
 
t
h
e
 
c
h
a
i
n
 
r
u
n
s
 
b
a
c
k
 
t
h
r
o
u
g
h
 
t
h
e
 
m
o
v
e
r
"
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
j
a
m
s
(
S
o
m
e
(
m
o
v
e
r
)
)
,
 
"
r
o
w
 
{
y
}
:
 
w
i
t
h
o
u
t
 
t
h
e
 
m
o
v
e
r
 
i
t
 
c
l
e
a
r
s
"
)
;
 
 
 
 
}
}
/
/
/
 
I
n
 
t
h
e
 
t
a
n
k
'
s
 
r
o
w
 
t
h
e
 
t
a
n
k
'
s
 
o
w
n
 
w
a
l
k
 
s
k
i
p
s
 
i
t
 
a
n
d
 
c
l
e
a
r
s
,
 
s
o
 
i
t
 
i
s
 
n
o
t
/
/
/
 
k
e
p
t
;
 
t
h
e
 
i
n
f
a
n
t
r
y
m
a
n
'
s
 
r
u
n
s
 
t
h
r
o
u
g
h
 
t
h
e
 
t
a
n
k
 
a
n
d
 
j
a
m
s
,
 
s
o
 
i
t
 
i
s
,
 
a
n
d
 
t
h
e
/
/
/
 
t
a
n
k
 
s
t
i
l
l
 
w
a
l
k
s
 
i
t
s
 
o
w
n
.
#
[
t
e
s
t
]
f
n
 
a
_
k
e
p
t
_
c
h
a
i
n
_
a
n
s
w
e
r
s
_
a
_
m
o
v
e
r
_
i
t
_
r
u
n
s
_
t
h
r
o
u
g
h
_
b
y
_
i
t
s
_
o
w
n
_
w
a
l
k
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
s
i
m
,
 
[
t
a
n
k
,
 
i
n
f
a
n
t
r
y
m
a
n
]
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
f
a
c
t
s
 
=
 
E
n
t
r
y
F
a
c
t
s
:
:
f
i
t
t
e
d
(
&
s
i
m
)
;
 
 
 
 
l
e
t
 
t
e
r
r
a
i
n
 
=
 
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
l
e
t
 
i
n
d
e
x
 
=
 
t
e
r
r
a
i
n
.
r
e
g
u
l
a
r
_
c
e
l
l
_
i
n
d
e
x
(
(
1
1
,
 
1
0
)
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
l
e
t
 
a
s
k
 
=
 
|
m
o
v
e
r
|
 
{
 
 
 
 
 
 
 
 
f
a
c
t
s
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
d
e
2
_
c
h
a
i
n
(
i
n
d
e
x
,
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
G
r
o
u
n
d
,
 
S
o
m
e
(
m
o
v
e
r
)
,
 
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
s
t
a
r
_
c
o
d
e
2
_
c
h
a
i
n
(
(
1
1
,
 
1
0
)
,
 
M
o
v
e
m
e
n
t
L
a
y
e
r
:
:
G
r
o
u
n
d
,
 
S
o
m
e
(
m
o
v
e
r
)
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
}
;
 
 
 
 
a
s
s
e
r
t
!
(
!
a
s
k
(
t
a
n
k
)
,
 
"
t
h
e
 
t
a
n
k
'
s
 
o
w
n
 
w
a
l
k
 
s
k
i
p
s
 
i
t
 
a
n
d
 
c
l
e
a
r
s
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
f
a
c
t
s
.
i
s
_
e
m
p
t
y
(
)
,
 
 
 
 
 
 
 
 
"
a
 
w
a
l
k
 
t
h
a
t
 
s
k
i
p
p
e
d
 
i
t
s
 
m
o
v
e
r
 
i
s
 
n
o
t
 
k
e
p
t
"
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
!
(
a
s
k
(
i
n
f
a
n
t
r
y
m
a
n
)
,
 
"
t
h
e
 
c
h
a
i
n
 
r
u
n
s
 
t
h
r
o
u
g
h
 
t
h
e
 
t
a
n
k
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
!
f
a
c
t
s
.
i
s
_
e
m
p
t
y
(
)
,
 
"
t
h
e
 
i
n
f
a
n
t
r
y
m
a
n
'
s
 
w
a
l
k
 
i
s
 
k
e
p
t
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
!
a
s
k
(
t
a
n
k
)
,
 
"
t
h
e
 
t
a
n
k
 
s
t
i
l
l
 
w
a
l
k
s
 
i
t
s
 
o
w
n
"
)
;
}
/
/
/
 
A
 
b
a
t
c
h
e
d
 
a
n
s
w
e
r
 
i
s
 
t
h
e
 
s
e
a
r
c
h
 
F
i
n
d
_
P
a
t
h
 
m
a
k
e
s
 
i
t
s
e
l
f
 
o
n
 
t
h
e
 
s
a
m
e
 
w
o
r
l
d
:
/
/
/
 
a
 
n
o
-
q
u
e
u
e
 
r
e
q
u
e
s
t
 
a
t
 
u
r
g
e
n
c
y
 
0
;
 
a
 
c
o
d
e
-
2
 
l
a
d
d
e
r
 
a
t
 
u
r
g
e
n
c
y
 
1
,
 
w
h
o
s
e
/
/
/
 
m
a
r
k
e
r
s
 
f
a
l
l
 
b
a
c
k
 
t
o
 
t
h
e
 
c
o
d
e
-
2
 
c
h
a
i
n
,
 
a
n
d
 
a
t
 
2
,
 
f
o
r
 
t
h
e
 
t
a
n
k
 
w
h
o
s
e
 
c
h
a
i
n
/
/
/
 
r
u
n
s
 
t
h
r
o
u
g
h
 
i
t
s
 
o
w
n
 
c
e
l
l
 
a
n
d
 
f
o
r
 
t
h
e
 
i
n
f
a
n
t
r
y
m
a
n
.
#
[
t
e
s
t
]
f
n
 
a
_
b
a
t
c
h
e
d
_
a
n
s
w
e
r
_
i
s
_
t
h
e
_
s
e
r
i
a
l
_
s
e
a
r
c
h
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
f
o
r
 
(
k
i
n
d
,
 
u
r
g
e
n
c
y
)
 
i
n
 
[
 
 
 
 
 
 
 
 
(
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
,
 
0
)
,
 
 
 
 
 
 
 
 
(
C
O
D
E
2
,
 
1
)
,
 
 
 
 
 
 
 
 
(
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
C
o
d
e
2
L
a
d
d
e
r
 
{
 
u
r
g
e
n
c
y
:
 
2
 
}
,
 
2
)
,
 
 
 
 
]
 
{
 
 
 
 
 
 
 
 
f
o
r
 
m
o
v
e
r
 
i
n
 
0
.
.
2
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
a
r
c
h
 
=
 
|
b
a
t
c
h
e
d
:
 
b
o
o
l
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
m
o
v
e
r
s
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
d
 
=
 
m
o
v
e
r
s
[
m
o
v
e
r
]
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
k
i
n
d
 
!
=
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
r
a
m
e
 
=
 
s
i
m
.
s
e
s
s
i
o
n
.
b
i
n
a
r
y
_
f
r
a
m
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
u
n
t
i
m
e
 
=
 
&
m
u
t
 
s
i
m
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
u
b
s
t
r
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
_
m
u
t
(
i
d
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
v
i
g
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
a
t
h
_
r
u
n
t
i
m
e
_
m
u
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
n
t
i
m
e
.
s
e
t
_
p
a
t
h
_
b
l
o
c
k
e
d
_
f
o
r
_
t
e
s
t
(
u
r
g
e
n
c
y
 
=
=
 
2
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
n
t
i
m
e
.
s
t
a
r
t
_
b
l
o
c
k
e
d
(
f
r
a
m
e
,
 
0
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
b
a
t
c
h
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
k
i
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
!
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
k
i
n
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
t
h
e
 
r
e
q
u
e
s
t
 
c
l
a
i
m
s
 
i
t
"
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
e
q
u
e
s
t
 
=
 
m
a
t
c
h
 
k
i
n
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
C
o
d
e
2
L
a
d
d
e
r
 
{
 
u
r
g
e
n
c
y
 
}
 
=
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
c
o
d
e
2
_
l
a
d
d
e
r
_
r
e
q
u
e
s
t
(
i
d
,
 
u
r
g
e
n
c
y
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
R
e
t
r
y
R
e
c
u
r
s
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
S
t
r
a
i
g
h
t
R
e
e
n
t
r
y
 
{
 
.
.
 
}
 
=
>
 
s
i
m
.
n
o
_
q
u
e
u
e
_
r
e
q
u
e
s
t
(
i
d
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
a
 
r
e
q
u
e
s
t
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
r
e
q
u
e
s
t
.
u
r
g
e
n
c
y
,
 
u
r
g
e
n
c
y
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
o
u
n
d
 
=
 
s
i
m
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
o
o
t
_
f
i
n
d
_
p
a
t
h
(
&
r
e
q
u
e
s
t
,
 
&
r
u
l
e
s
,
 
N
o
n
e
,
 
&
m
u
t
 
F
r
a
m
e
E
f
f
e
c
t
s
:
:
d
e
f
a
u
l
t
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
F
i
n
d
_
P
a
t
h
 
r
u
n
s
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
b
a
t
c
h
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
u
s
e
d
[
k
i
n
d
.
k
i
n
d
(
)
]
,
 
1
,
 
"
F
i
n
d
_
P
a
t
h
 
u
s
e
d
 
t
h
e
 
a
n
s
w
e
r
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
a
t
c
h
.
r
e
a
d
y
[
&
i
d
]
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
R
e
a
d
y
S
l
o
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
l
a
i
m
e
d
:
 
t
r
u
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
q
u
e
s
t
:
 
k
i
n
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
n
s
w
e
r
:
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
o
u
t
e
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
i
d
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
f
o
u
n
d
,
 
r
o
u
t
e
.
n
a
v
i
g
a
t
i
o
n
.
p
a
t
h
_
r
e
p
l
a
y
(
)
.
d
i
r
e
c
t
i
o
n
s
(
)
.
t
o
_
v
e
c
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
r
i
a
l
 
=
 
s
e
a
r
c
h
(
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
!
s
e
r
i
a
l
.
1
.
i
s
_
e
m
p
t
y
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
u
r
g
e
n
c
y
 
{
u
r
g
e
n
c
y
}
,
 
m
o
v
e
r
 
{
m
o
v
e
r
}
 
r
o
u
t
e
s
"
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
e
a
r
c
h
(
t
r
u
e
)
,
 
s
e
r
i
a
l
,
 
"
u
r
g
e
n
c
y
 
{
u
r
g
e
n
c
y
}
,
 
m
o
v
e
r
 
{
m
o
v
e
r
}
"
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
A
n
 
a
n
s
w
e
r
 
s
e
r
v
e
s
 
o
n
l
y
 
t
h
e
 
r
e
q
u
e
s
t
 
i
t
 
w
a
s
 
c
o
m
p
u
t
e
d
 
f
o
r
:
 
t
h
e
 
s
a
m
e
 
l
a
d
d
e
r
/
/
/
 
a
s
k
i
n
g
 
a
t
 
u
r
g
e
n
c
y
 
2
 
s
e
a
r
c
h
e
s
 
f
o
r
 
i
t
s
e
l
f
.
#
[
t
e
s
t
]
f
n
 
a
n
_
a
n
s
w
e
r
_
f
o
r
_
a
n
o
t
h
e
r
_
r
e
q
u
e
s
t
_
i
s
_
n
o
t
_
u
s
e
d
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
[
t
a
n
k
,
 
_
]
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
C
O
D
E
2
 
 
 
 
)
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
!
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
 
 
 
 
C
O
D
E
2
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
"
a
n
 
a
n
s
w
e
r
e
d
 
F
o
o
t
 
n
o
 
l
o
n
g
e
r
 
w
a
i
t
s
"
 
 
 
 
)
;
 
 
 
 
l
e
t
 
r
e
q
u
e
s
t
 
=
 
s
i
m
.
c
o
d
e
2
_
l
a
d
d
e
r
_
r
e
q
u
e
s
t
(
t
a
n
k
,
 
2
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
s
i
m
.
f
o
o
t
_
f
i
n
d
_
p
a
t
h
(
&
r
e
q
u
e
s
t
,
 
&
r
u
l
e
s
,
 
N
o
n
e
,
 
&
m
u
t
 
F
r
a
m
e
E
f
f
e
c
t
s
:
:
d
e
f
a
u
l
t
(
)
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
F
i
n
d
_
P
a
t
h
 
r
u
n
s
"
)
;
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
u
s
e
d
,
 
[
0
,
 
0
]
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
b
a
t
c
h
.
r
e
a
d
y
[
&
t
a
n
k
]
.
a
n
s
w
e
r
.
i
s
_
s
o
m
e
(
)
,
 
 
 
 
 
 
 
 
"
t
h
e
 
u
n
u
s
e
d
 
a
n
s
w
e
r
 
i
s
 
l
e
f
t
 
f
o
r
 
t
h
e
 
f
r
a
m
e
"
 
 
 
 
)
;
}
/
/
/
 
A
 
c
o
d
e
-
2
 
r
e
-
p
a
t
h
 
a
 
c
a
p
p
e
d
 
p
a
s
s
 
l
e
a
v
e
s
 
o
u
t
 
k
e
e
p
s
 
t
h
e
 
u
r
g
e
n
c
y
 
i
t
 
r
e
g
i
s
t
e
r
e
d
/
/
/
 
a
t
 
w
h
i
l
e
 
i
t
s
 
F
o
o
t
 
r
e
g
i
s
t
e
r
s
 
i
t
 
a
g
a
i
n
,
 
a
n
d
 
l
o
s
e
s
 
i
t
 
w
h
e
n
 
a
 
p
a
s
s
 
f
i
n
d
s
 
n
o
/
/
/
 
r
e
g
i
s
t
r
a
t
i
o
n
 
a
t
 
a
l
l
.
 
T
h
e
 
k
e
p
t
 
u
r
g
e
n
c
i
e
s
 
a
n
d
 
t
h
e
 
t
u
r
n
 
a
r
e
 
s
a
v
e
d
 
a
n
d
 
h
a
s
h
e
d
.
#
[
t
e
s
t
]
f
n
 
a
_
l
e
f
t
_
o
u
t
_
c
o
d
e
2
_
r
e
p
a
t
h
_
k
e
e
p
s
_
i
t
s
_
u
r
g
e
n
c
y
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
[
t
a
n
k
,
 
i
n
f
a
n
t
r
y
]
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
l
e
t
 
o
t
h
e
r
s
 
=
 
1
_
0
0
0
_
0
0
0
.
.
1
_
0
0
0
_
0
0
0
 
+
 
S
E
A
R
C
H
E
S
_
P
E
R
_
P
A
S
S
 
a
s
 
u
6
4
;
 
 
 
 
l
e
t
 
l
e
a
v
e
_
o
u
t
 
=
 
|
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
f
o
r
 
i
d
 
i
n
 
o
t
h
e
r
s
.
c
l
o
n
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
C
O
D
E
2
 
 
 
 
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
.
n
e
x
t
_
r
e
p
a
t
h
[
1
]
 
=
 
o
t
h
e
r
s
.
s
t
a
r
t
;
 
 
 
 
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
s
i
m
.
f
i
n
i
s
h
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
}
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
C
O
D
E
2
 
 
 
 
)
)
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
i
n
f
a
n
t
r
y
,
 
 
 
 
 
 
 
 
C
O
D
E
2
 
 
 
 
)
)
;
 
 
 
 
l
e
a
v
e
_
o
u
t
(
&
m
u
t
 
s
i
m
)
;
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
a
s
s
e
r
t
!
(
!
b
a
t
c
h
.
a
n
s
w
e
r
e
d
.
c
o
n
t
a
i
n
s
(
&
t
a
n
k
)
 
&
&
 
!
b
a
t
c
h
.
a
n
s
w
e
r
e
d
.
c
o
n
t
a
i
n
s
(
&
i
n
f
a
n
t
r
y
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
b
a
t
c
h
.
l
e
f
t
_
o
u
t
_
c
o
d
e
2
,
 
 
 
 
 
 
 
 
B
T
r
e
e
M
a
p
:
:
f
r
o
m
(
[
(
t
a
n
k
,
 
1
)
,
 
(
i
n
f
a
n
t
r
y
,
 
1
)
]
)
 
 
 
 
)
;
 
 
 
 
/
/
 
T
h
e
 
t
a
n
k
 
a
s
k
s
 
a
g
a
i
n
 
a
t
 
u
r
g
e
n
c
y
 
2
 
a
n
d
 
k
e
e
p
s
 
1
;
 
t
h
e
 
i
n
f
a
n
t
r
y
m
a
n
 
a
s
k
s
 
a
 
 
 
 
/
/
 
n
o
-
q
u
e
u
e
 
r
e
q
u
e
s
t
 
i
n
s
t
e
a
d
.
 
 
 
 
l
e
t
 
u
r
g
e
n
t
 
=
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
C
o
d
e
2
L
a
d
d
e
r
 
{
 
u
r
g
e
n
c
y
:
 
2
 
}
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
u
r
g
e
n
t
 
 
 
 
)
)
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
i
n
f
a
n
t
r
y
,
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
[
.
.
2
]
,
 
 
 
 
 
 
 
 
[
(
t
a
n
k
,
 
C
O
D
E
2
)
,
 
(
i
n
f
a
n
t
r
y
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
]
 
 
 
 
)
;
 
 
 
 
l
e
t
 
b
y
t
e
s
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
s
a
v
e
(
&
s
i
m
,
 
0
,
 
0
,
 
"
l
e
f
t
_
o
u
t
_
c
o
d
e
2
"
,
 
0
)
;
 
 
 
 
l
e
t
 
r
e
s
t
o
r
e
d
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
l
o
a
d
(
&
b
y
t
e
s
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
t
h
e
 
s
a
v
e
 
l
o
a
d
s
"
)
 
 
 
 
 
 
 
 
.
s
i
m
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
r
e
s
t
o
r
e
d
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
l
e
f
t
_
o
u
t
_
c
o
d
e
2
,
 
 
 
 
 
 
 
 
B
T
r
e
e
M
a
p
:
:
f
r
o
m
(
[
(
t
a
n
k
,
 
1
)
,
 
(
i
n
f
a
n
t
r
y
,
 
1
)
]
)
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
r
e
s
t
o
r
e
d
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
n
e
x
t
_
r
e
p
a
t
h
,
 
 
 
 
 
 
 
 
[
0
,
 
t
a
n
k
]
,
 
 
 
 
 
 
 
 
"
t
h
e
 
t
u
r
n
 
r
e
s
u
m
e
s
 
a
t
 
t
h
e
 
t
a
n
k
"
 
 
 
 
)
;
 
 
 
 
l
e
t
 
h
a
s
h
 
=
 
s
i
m
.
s
t
a
t
e
_
h
a
s
h
(
)
;
 
 
 
 
l
e
t
 
k
e
p
t
 
=
 
s
t
d
:
:
m
e
m
:
:
t
a
k
e
(
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
.
l
e
f
t
_
o
u
t
_
c
o
d
e
2
)
;
 
 
 
 
a
s
s
e
r
t
_
n
e
!
(
s
i
m
.
s
t
a
t
e
_
h
a
s
h
(
)
,
 
h
a
s
h
,
 
"
t
h
e
 
k
e
p
t
 
u
r
g
e
n
c
i
e
s
 
a
r
e
 
h
a
s
h
e
d
"
)
;
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
.
l
e
f
t
_
o
u
t
_
c
o
d
e
2
 
=
 
k
e
p
t
;
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
.
n
e
x
t
_
r
e
p
a
t
h
 
=
 
[
0
;
 
2
]
;
 
 
 
 
a
s
s
e
r
t
_
n
e
!
(
s
i
m
.
s
t
a
t
e
_
h
a
s
h
(
)
,
 
h
a
s
h
,
 
"
t
h
e
 
t
u
r
n
 
i
s
 
h
a
s
h
e
d
"
)
;
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
.
n
e
x
t
_
r
e
p
a
t
h
 
=
 
[
0
,
 
t
a
n
k
]
;
 
 
 
 
l
e
a
v
e
_
o
u
t
(
&
m
u
t
 
s
i
m
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
l
e
f
t
_
o
u
t
_
c
o
d
e
2
,
 
 
 
 
 
 
 
 
B
T
r
e
e
M
a
p
:
:
f
r
o
m
(
[
(
t
a
n
k
,
 
1
)
]
)
,
 
 
 
 
 
 
 
 
"
o
n
l
y
 
t
h
e
 
c
o
d
e
-
2
 
r
e
-
p
a
t
h
 
i
s
 
k
e
p
t
"
 
 
 
 
)
;
 
 
 
 
/
/
 
A
 
p
a
s
s
 
w
i
t
h
 
n
o
 
r
e
g
i
s
t
r
a
t
i
o
n
 
a
t
 
a
l
l
 
k
e
e
p
s
 
n
o
t
h
i
n
g
.
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
f
i
n
i
s
h
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
a
s
s
e
r
t
!
(
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
l
e
f
t
_
o
u
t
_
c
o
d
e
2
.
i
s
_
e
m
p
t
y
(
)
)
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
u
r
g
e
n
t
 
 
 
 
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
,
 
[
(
t
a
n
k
,
 
u
r
g
e
n
t
)
]
)
;
}
/
/
/
 
A
 
t
a
n
k
,
 
t
h
e
n
 
a
n
 
i
n
f
a
n
t
r
y
m
a
n
,
 
b
l
o
c
k
e
d
 
w
i
t
h
 
c
o
d
e
 
2
 
b
e
h
i
n
d
 
a
 
t
a
n
k
 
t
h
a
t
/
/
/
 
c
a
n
n
o
t
 
m
o
v
e
 
r
e
g
i
s
t
e
r
s
 
a
 
r
e
-
p
a
t
h
 
a
t
 
u
r
g
e
n
c
y
 
1
.
 
T
h
e
n
 
a
 
f
u
l
l
 
t
u
r
n
 
o
f
 
o
t
h
e
r
/
/
/
 
u
r
g
e
n
c
y
-
1
 
r
e
-
p
a
t
h
s
 
g
o
e
s
 
f
i
r
s
t
 
e
v
e
r
y
 
f
r
a
m
e
:
 
i
t
s
 
b
l
o
c
k
a
g
e
 
t
i
m
e
r
 
r
u
n
s
 
o
u
t
 
a
s
/
/
/
 
i
t
 
w
a
i
t
s
,
 
a
n
d
 
o
n
c
e
 
t
h
e
 
p
a
s
s
 
a
n
s
w
e
r
s
 
i
t
,
 
i
t
s
 
o
w
n
 
l
a
d
d
e
r
 
(
D
r
i
v
e
'
s
,
 
t
h
e
n
/
/
/
 
W
a
l
k
'
s
)
 
t
a
k
e
s
 
t
h
e
 
a
n
s
w
e
r
,
 
s
e
a
r
c
h
e
d
 
a
t
 
t
h
e
 
u
r
g
e
n
c
y
 
1
 
i
t
 
f
i
r
s
t
 
a
s
k
e
d
 
a
t
.
#
[
t
e
s
t
]
f
n
 
a
_
l
a
d
d
e
r
_
l
e
f
t
_
o
u
t
_
p
a
s
t
_
i
t
s
_
b
l
o
c
k
a
g
e
_
t
i
m
e
r
_
t
a
k
e
s
_
i
t
s
_
f
i
r
s
t
_
u
r
g
e
n
c
y
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
d
e
l
a
y
 
=
 
r
u
l
e
s
.
g
e
n
e
r
a
l
.
b
l
o
c
k
a
g
e
_
p
a
t
h
_
d
e
l
a
y
_
t
i
c
k
s
;
 
 
 
 
a
s
s
e
r
t
!
(
d
e
l
a
y
 
>
 
0
,
 
"
t
h
e
 
b
l
o
c
k
a
g
e
 
t
i
m
e
r
 
r
u
n
s
:
 
{
d
e
l
a
y
}
"
)
;
 
 
 
 
l
e
t
 
o
t
h
e
r
s
 
=
 
1
_
0
0
0
_
0
0
0
.
.
1
_
0
0
0
_
0
0
0
 
+
 
S
E
A
R
C
H
E
S
_
P
E
R
_
P
A
S
S
 
a
s
 
u
6
4
;
 
 
 
 
f
o
r
 
f
o
l
l
o
w
e
r
 
i
n
 
[
"
T
A
N
K
"
,
 
"
E
1
"
]
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
g
r
i
d
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
f
o
r
 
x
 
i
n
 
6
.
.
1
8
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
H
U
T
"
,
 
(
x
,
 
9
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
H
U
T
"
,
 
(
x
,
 
1
1
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
m
o
v
e
r
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
f
o
l
l
o
w
e
r
,
 
(
8
,
 
1
0
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
t
u
c
k
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
S
T
U
C
K
"
,
 
(
1
2
,
 
1
0
)
)
;
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
m
o
v
e
r
,
 
(
2
4
,
 
1
0
)
)
;
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
s
t
u
c
k
,
 
(
2
4
,
 
1
0
)
)
;
 
 
 
 
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
l
i
v
e
 
=
 
|
s
i
m
:
 
&
S
i
m
u
l
a
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
s
u
b
s
t
r
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
m
o
v
e
r
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
v
i
g
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
a
t
h
_
r
u
n
t
i
m
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
d
e
2
_
u
r
g
e
n
c
y
(
s
i
m
.
s
e
s
s
i
o
n
.
b
i
n
a
r
y
_
f
r
a
m
e
(
)
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
/
/
 
I
t
 
r
o
u
t
e
s
,
 
r
o
l
l
s
 
u
p
 
t
o
 
t
h
e
 
s
t
u
c
k
 
t
a
n
k
 
a
n
d
 
r
e
g
i
s
t
e
r
s
 
a
 
r
e
-
p
a
t
h
.
 
 
 
 
 
 
 
 
f
o
r
 
_
 
i
n
 
0
.
.
3
0
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
s
i
m
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
a
t
h
_
b
a
t
c
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
r
e
f
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
e
n
d
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
n
t
a
i
n
s
(
&
(
m
o
v
e
r
,
 
C
O
D
E
2
)
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
e
a
k
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
r
e
f
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
e
n
d
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
n
t
a
i
n
s
(
&
(
m
o
v
e
r
,
 
C
O
D
E
2
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
{
f
o
l
l
o
w
e
r
}
 
i
s
 
b
l
o
c
k
e
d
 
w
i
t
h
 
c
o
d
e
 
2
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
l
e
f
t
_
o
u
t
_
a
t
_
2
 
=
 
0
;
 
 
 
 
 
 
 
 
f
o
r
 
_
 
i
n
 
0
.
.
3
0
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
i
d
 
i
n
 
o
t
h
e
r
s
.
c
l
o
n
e
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
C
O
D
E
2
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
.
n
e
x
t
_
r
e
p
a
t
h
[
1
]
 
=
 
o
t
h
e
r
s
.
s
t
a
r
t
;
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
b
a
t
c
h
.
a
n
s
w
e
r
e
d
.
c
o
n
t
a
i
n
s
(
&
m
o
v
e
r
)
,
 
"
{
f
o
l
l
o
w
e
r
}
 
w
a
i
t
s
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
b
a
t
c
h
.
p
e
n
d
i
n
g
.
c
o
n
t
a
i
n
s
(
&
(
m
o
v
e
r
,
 
C
O
D
E
2
)
)
 
&
&
 
l
i
v
e
(
&
s
i
m
)
 
=
=
 
2
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
f
t
_
o
u
t
_
a
t
_
2
 
+
=
 
1
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
l
e
f
t
_
o
u
t
_
a
t
_
2
 
=
=
 
3
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
e
a
k
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
l
e
f
t
_
o
u
t
_
a
t
_
2
,
 
3
,
 
"
{
f
o
l
l
o
w
e
r
}
 
w
a
i
t
s
 
p
a
s
t
 
i
t
s
 
b
l
o
c
k
a
g
e
 
t
i
m
e
r
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
u
s
e
d
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
u
s
e
d
[
C
O
D
E
2
.
k
i
n
d
(
)
]
;
 
 
 
 
 
 
 
 
s
i
m
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
b
a
t
c
h
.
a
n
s
w
e
r
e
d
.
c
o
n
t
a
i
n
s
(
&
m
o
v
e
r
)
,
 
"
{
f
o
l
l
o
w
e
r
}
 
i
s
 
a
n
s
w
e
r
e
d
"
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
b
a
t
c
h
.
u
s
e
d
[
C
O
D
E
2
.
k
i
n
d
(
)
]
,
 
 
 
 
 
 
 
 
 
 
 
 
u
s
e
d
 
+
 
1
,
 
 
 
 
 
 
 
 
 
 
 
 
"
{
f
o
l
l
o
w
e
r
}
'
s
 
l
a
d
d
e
r
 
t
a
k
e
s
 
t
h
e
 
u
r
g
e
n
c
y
-
1
 
a
n
s
w
e
r
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
}
/
/
/
 
A
 
r
e
q
u
e
s
t
 
w
h
o
s
e
 
t
a
r
g
e
t
 
r
e
d
i
r
e
c
t
s
 
(
a
 
b
u
i
l
d
i
n
g
 
o
n
 
t
h
e
 
d
e
s
t
i
n
a
t
i
o
n
)
 
i
s
 
l
e
f
t
/
/
/
 
t
o
 
t
h
e
 
F
o
o
t
'
s
 
o
w
n
 
F
i
n
d
_
P
a
t
h
,
 
w
h
i
c
h
 
r
e
t
a
r
g
e
t
s
 
i
t
s
 
N
a
v
C
o
m
 
b
e
f
o
r
e
 
s
e
a
r
c
h
i
n
g
.
#
[
t
e
s
t
]
f
n
 
a
_
r
e
d
i
r
e
c
t
e
d
_
r
e
q
u
e
s
t
_
i
s
_
l
e
f
t
_
t
o
_
f
i
n
d
_
p
a
t
h
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
[
t
a
n
k
,
 
_
]
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
H
U
T
"
,
 
(
2
0
,
 
1
0
)
)
;
 
 
 
 
l
e
t
 
d
e
s
t
i
n
a
t
i
o
n
 
=
 
s
i
m
.
c
o
d
e
2
_
l
a
d
d
e
r
_
r
e
q
u
e
s
t
(
t
a
n
k
,
 
1
)
.
u
n
w
r
a
p
(
)
.
d
e
s
t
i
n
a
t
i
o
n
;
 
 
 
 
l
e
t
 
a
n
s
w
e
r
 
=
 
s
i
m
 
 
 
 
 
 
 
 
.
f
i
n
d
_
p
a
t
h
_
t
a
r
g
e
t
_
a
n
s
w
e
r
(
t
a
n
k
,
 
d
e
s
t
i
n
a
t
i
o
n
,
 
&
r
u
l
e
s
)
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
t
h
e
 
p
r
e
c
h
e
c
k
 
a
d
m
i
t
s
 
t
h
e
 
s
e
a
r
c
h
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
s
i
m
.
f
i
n
d
_
p
a
t
h
_
r
e
d
i
r
e
c
t
(
t
a
n
k
,
 
d
e
s
t
i
n
a
t
i
o
n
,
 
a
n
s
w
e
r
,
 
&
r
u
l
e
s
)
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
s
o
m
e
(
)
,
 
 
 
 
 
 
 
 
"
t
h
e
 
b
u
i
l
d
i
n
g
 
o
n
 
t
h
e
 
d
e
s
t
i
n
a
t
i
o
n
 
r
e
d
i
r
e
c
t
s
 
(
c
o
d
e
 
{
a
n
s
w
e
r
}
)
"
 
 
 
 
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
C
O
D
E
2
 
 
 
 
)
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
r
e
a
d
y
[
&
t
a
n
k
]
.
a
n
s
w
e
r
,
 
N
o
n
e
)
;
 
 
 
 
l
e
t
 
r
e
q
u
e
s
t
 
=
 
s
i
m
.
c
o
d
e
2
_
l
a
d
d
e
r
_
r
e
q
u
e
s
t
(
t
a
n
k
,
 
1
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
s
i
m
.
f
o
o
t
_
f
i
n
d
_
p
a
t
h
(
&
r
e
q
u
e
s
t
,
 
&
r
u
l
e
s
,
 
N
o
n
e
,
 
&
m
u
t
 
F
r
a
m
e
E
f
f
e
c
t
s
:
:
d
e
f
a
u
l
t
(
)
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
F
i
n
d
_
P
a
t
h
 
r
u
n
s
"
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
u
s
e
d
,
 
[
0
,
 
0
]
)
;
}
/
/
/
 
W
h
e
n
 
F
i
n
d
_
N
e
a
r
b
y
_
P
a
s
s
a
b
l
e
_
C
e
l
l
 
f
i
n
d
s
 
n
o
 
c
e
l
l
 
n
e
a
r
 
a
 
c
o
d
e
-
7
 
t
a
r
g
e
t
,
/
/
/
 
F
i
n
d
_
P
a
t
h
 
h
e
a
d
s
 
f
o
r
 
t
h
e
 
z
e
r
o
 
c
e
l
l
 
i
t
 
r
e
t
u
r
n
s
 
(
0
x
0
0
4
D
3
D
D
8
.
.
0
x
0
0
4
D
3
E
0
3
 
h
a
s
/
/
/
 
n
o
 
i
n
v
a
l
i
d
-
c
e
l
l
 
t
e
s
t
)
.
 
W
i
t
h
 
n
o
 
c
e
l
l
 
a
l
l
o
c
a
t
e
d
 
t
h
e
r
e
,
 
a
s
 
o
n
 
r
e
t
a
i
l
 
m
a
p
s
,
/
/
/
 
t
h
a
t
 
i
s
 
t
h
e
 
s
h
a
r
e
d
 
D
u
m
m
y
,
 
w
h
i
c
h
 
G
e
t
C
e
l
l
 
s
t
a
m
p
s
 
(
0
x
0
0
4
D
3
D
F
1
)
 
b
e
f
o
r
e
 
t
h
e
/
/
/
 
d
e
s
t
i
n
a
t
i
o
n
 
s
e
t
t
e
r
 
r
e
a
d
s
 
i
t
.
 
T
h
e
 
s
e
a
r
c
h
 
c
a
n
n
o
t
 
r
e
a
c
h
 
i
t
,
 
a
n
d
 
t
h
e
 
f
r
a
m
e
/
/
/
 
g
o
e
s
 
o
n
 
(
#
4
2
6
9
)
.
#
[
t
e
s
t
]
f
n
 
a
_
c
o
d
e
7
_
r
e
d
i
r
e
c
t
_
w
i
t
h
o
u
t
_
a
_
n
e
a
r
b
y
_
c
e
l
l
_
h
e
a
d
s
_
f
o
r
_
t
h
e
_
z
e
r
o
_
c
e
l
l
(
)
 
{
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
s
i
m
:
:
m
o
v
e
m
e
n
t
:
:
f
r
e
s
h
_
o
r
a
c
l
e
_
s
e
a
m
;
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
[
t
a
n
k
,
 
_
]
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
H
U
T
"
,
 
(
2
0
,
 
1
0
)
)
;
 
 
 
 
l
e
t
 
a
l
l
o
c
a
t
e
d
:
 
V
e
c
<
_
>
 
=
 
(
0
.
.
3
2
)
 
 
 
 
 
 
 
 
.
f
l
a
t
_
m
a
p
(
|
y
|
 
(
0
.
.
3
2
)
.
m
a
p
(
m
o
v
e
 
|
x
|
 
(
x
,
 
y
)
)
)
 
 
 
 
 
 
 
 
.
f
i
l
t
e
r
(
|
&
c
e
l
l
|
 
c
e
l
l
 
!
=
 
(
0
,
 
0
)
)
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
l
e
t
 
t
e
r
r
a
i
n
 
=
 
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
t
e
r
r
a
i
n
.
t
e
s
t
_
s
e
t
_
n
a
t
i
v
e
_
a
l
l
o
c
a
t
e
d
_
c
e
l
l
s
(
&
a
l
l
o
c
a
t
e
d
)
;
 
 
 
 
l
e
t
 
r
e
q
u
e
s
t
 
=
 
s
i
m
.
c
o
d
e
2
_
l
a
d
d
e
r
_
r
e
q
u
e
s
t
(
t
a
n
k
,
 
1
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
l
e
t
 
a
n
s
w
e
r
 
=
 
s
i
m
 
 
 
 
 
 
 
 
.
f
i
n
d
_
p
a
t
h
_
t
a
r
g
e
t
_
a
n
s
w
e
r
(
t
a
n
k
,
 
r
e
q
u
e
s
t
.
d
e
s
t
i
n
a
t
i
o
n
,
 
&
r
u
l
e
s
)
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
n
s
w
e
r
,
 
S
o
m
e
(
7
)
,
 
"
t
h
e
 
h
u
t
 
o
n
 
t
h
e
 
d
e
s
t
i
n
a
t
i
o
n
 
a
n
s
w
e
r
s
 
c
o
d
e
 
7
"
)
;
 
 
 
 
l
e
t
 
c
e
l
l
 
=
 
|
c
o
o
r
d
:
 
D
r
i
v
e
C
o
o
r
d
|
 
(
c
o
o
r
d
.
x
 
/
 
2
5
6
,
 
c
o
o
r
d
.
y
 
/
 
2
5
6
)
;
 
 
 
 
f
r
e
s
h
_
o
r
a
c
l
e
_
s
e
a
m
:
:
i
n
s
t
a
l
l
_
n
e
a
r
b
y
_
o
n
l
y
(
v
e
c
!
[
N
o
n
e
,
 
N
o
n
e
]
)
;
 
 
 
 
/
/
 
A
n
 
e
a
r
l
i
e
r
 
m
i
s
s
 
l
e
f
t
 
t
h
e
 
D
u
m
m
y
 
a
t
 
a
n
o
t
h
e
r
 
c
e
l
l
.
 
 
 
 
l
e
t
 
d
u
m
m
y
 
=
 
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
s
h
a
r
e
d
_
c
e
l
l
_
d
u
m
m
y
(
)
;
 
 
 
 
d
u
m
m
y
.
s
t
a
m
p
_
c
o
o
r
d
(
5
,
 
6
)
;
 
 
 
 
l
e
t
 
g
o
a
l
 
=
 
s
i
m
.
f
i
n
d
_
p
a
t
h
_
g
o
a
l
_
f
o
r
_
a
n
s
w
e
r
(
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
r
e
q
u
e
s
t
.
d
e
s
t
i
n
a
t
i
o
n
,
 
 
 
 
 
 
 
 
7
,
 
 
 
 
 
 
 
 
&
r
u
l
e
s
,
 
 
 
 
 
 
 
 
&
m
u
t
 
F
r
a
m
e
E
f
f
e
c
t
s
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
)
;
 
 
 
 
l
e
t
 
m
o
v
i
n
g
_
t
o
 
=
 
s
i
m
 
 
 
 
 
 
 
 
.
s
u
b
s
t
r
a
t
e
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
s
 
 
 
 
 
 
 
 
.
g
e
t
(
t
a
n
k
)
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
.
l
o
c
o
m
o
t
o
r
 
 
 
 
 
 
 
 
.
a
s
_
r
e
f
(
)
 
 
 
 
 
 
 
 
.
a
n
d
_
t
h
e
n
(
|
l
o
c
o
|
 
l
o
c
o
.
s
e
l
e
c
t
e
d
_
d
r
i
v
e
_
r
u
n
t
i
m
e
(
)
)
 
 
 
 
 
 
 
 
.
a
n
d
_
t
h
e
n
(
|
r
u
n
t
i
m
e
|
 
r
u
n
t
i
m
e
.
r
e
t
a
i
n
e
d
(
)
)
 
 
 
 
 
 
 
 
.
a
n
d
_
t
h
e
n
(
|
d
r
i
v
e
|
 
d
r
i
v
e
.
d
e
s
t
i
n
a
t
i
o
n
(
)
)
;
 
 
 
 
l
e
t
 
f
o
u
n
d
 
=
 
s
i
m
.
f
o
o
t
_
f
i
n
d
_
p
a
t
h
(
&
r
e
q
u
e
s
t
,
 
&
r
u
l
e
s
,
 
N
o
n
e
,
 
&
m
u
t
 
F
r
a
m
e
E
f
f
e
c
t
s
:
:
d
e
f
a
u
l
t
(
)
)
;
 
 
 
 
l
e
t
 
(
_
,
 
u
n
u
s
e
d
)
 
=
 
f
r
e
s
h
_
o
r
a
c
l
e
_
s
e
a
m
:
:
f
i
n
i
s
h
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
g
o
a
l
.
m
a
p
(
c
e
l
l
)
,
 
O
k
(
(
0
,
 
0
)
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
m
o
v
i
n
g
_
t
o
.
m
a
p
(
c
e
l
l
)
,
 
 
 
 
 
 
 
 
S
o
m
e
(
(
0
,
 
0
)
)
,
 
 
 
 
 
 
 
 
"
M
o
v
e
_
T
o
 
r
e
a
d
s
 
t
h
e
 
s
t
a
m
p
e
d
 
D
u
m
m
y
"
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
f
o
u
n
d
,
 
O
k
(
c
r
a
t
e
:
:
s
i
m
:
:
m
o
v
e
m
e
n
t
:
:
F
i
n
d
P
a
t
h
R
e
s
u
l
t
:
:
F
a
i
l
e
d
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
u
n
u
s
e
d
,
 
0
,
 
"
e
a
c
h
 
F
i
n
d
_
P
a
t
h
 
a
s
k
e
d
 
f
o
r
 
o
n
e
 
n
e
a
r
b
y
 
c
e
l
l
"
)
;
}
/
/
/
 
E
a
c
h
 
a
n
s
w
e
r
 
i
s
 
i
t
s
 
s
e
a
r
c
h
'
s
 
o
w
n
,
 
w
h
a
t
e
v
e
r
 
t
h
r
e
a
d
 
r
a
n
 
i
t
:
 
t
h
e
 
s
a
m
e
/
/
/
 
s
e
a
r
c
h
e
s
 
o
n
e
 
a
t
 
a
 
t
i
m
e
 
o
n
 
t
h
i
s
 
t
h
r
e
a
d
,
 
r
e
a
d
i
n
g
 
e
v
e
r
y
 
e
n
t
r
y
 
f
a
c
t
 
f
r
o
m
 
t
h
e
/
/
/
 
w
o
r
l
d
,
 
a
g
r
e
e
,
 
f
o
r
 
n
o
-
q
u
e
u
e
 
r
e
q
u
e
s
t
s
 
a
n
d
 
c
o
d
e
-
2
 
l
a
d
d
e
r
s
,
 
t
h
e
 
u
r
g
e
n
c
y
-
2
/
/
/
 
o
n
e
s
 
s
t
a
r
t
e
d
 
f
i
r
s
t
.
 
M
o
v
e
r
s
 
a
l
o
n
g
 
t
h
e
 
m
a
p
 
e
d
g
e
 
s
t
a
m
p
 
t
h
e
 
s
h
a
r
e
d
 
D
u
m
m
y
 
f
r
o
m
/
/
/
 
t
h
e
i
r
 
f
i
n
i
s
h
i
n
g
 
p
a
s
s
e
s
.
#
[
t
e
s
t
]
f
n
 
b
a
t
c
h
e
d
_
a
n
s
w
e
r
s
_
d
o
_
n
o
t
_
d
e
p
e
n
d
_
o
n
_
t
h
e
_
t
h
r
e
a
d
s
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
_
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
m
u
t
 
m
o
v
e
r
s
 
=
 
V
e
c
:
:
n
e
w
(
)
;
 
 
 
 
f
o
r
 
i
 
i
n
 
0
.
.
1
2
u
1
6
 
{
 
 
 
 
 
 
 
 
l
e
t
 
t
a
n
k
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
T
A
N
K
"
,
 
(
2
 
+
 
2
 
*
 
i
,
 
1
)
)
;
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
a
n
k
,
 
(
2
9
 
-
 
2
 
*
 
i
,
 
1
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
i
n
f
a
n
t
r
y
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
E
1
"
,
 
(
1
,
 
3
 
+
 
2
 
*
 
i
)
)
;
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
i
n
f
a
n
t
r
y
,
 
(
1
,
 
2
9
 
-
 
2
 
*
 
i
)
)
;
 
 
 
 
 
 
 
 
/
/
 
T
a
n
k
s
 
r
e
p
e
a
t
 
a
 
n
o
-
q
u
e
u
e
 
r
e
q
u
e
s
t
,
 
i
n
f
a
n
t
r
y
m
e
n
 
a
 
c
o
d
e
-
2
 
l
a
d
d
e
r
'
s
,
 
 
 
 
 
 
 
 
/
/
 
e
v
e
r
y
 
t
h
i
r
d
 
a
t
 
u
r
g
e
n
c
y
 
2
.
 
 
 
 
 
 
 
 
l
e
t
 
l
a
d
d
e
r
 
=
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
C
o
d
e
2
L
a
d
d
e
r
 
{
 
 
 
 
 
 
 
 
 
 
 
 
u
r
g
e
n
c
y
:
 
i
f
 
i
 
%
 
3
 
=
=
 
2
 
{
 
2
 
}
 
e
l
s
e
 
{
 
1
 
}
,
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
m
o
v
e
r
s
.
e
x
t
e
n
d
(
[
(
t
a
n
k
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
,
 
(
i
n
f
a
n
t
r
y
,
 
l
a
d
d
e
r
)
]
)
;
 
 
 
 
}
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
f
o
r
 
&
(
i
d
,
 
r
e
q
u
e
s
t
)
 
i
n
 
&
m
o
v
e
r
s
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
q
u
e
s
t
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
}
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
s
i
m
.
p
a
t
h
_
g
r
i
d
_
s
n
a
p
s
h
o
t
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
l
e
t
 
c
o
u
n
t
s
 
=
 
s
i
m
.
m
o
v
e
m
e
n
t
_
p
a
s
s
_
c
a
c
h
e
.
c
u
r
r
e
n
t
_
b
l
o
c
k
e
r
_
p
l
a
n
e
(
)
;
 
 
 
 
l
e
t
 
d
u
m
m
y
 
=
 
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
s
h
a
r
e
d
_
c
e
l
l
_
d
u
m
m
y
(
)
;
 
 
 
 
l
e
t
 
r
e
a
d
y
 
=
 
&
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
r
e
a
d
y
;
 
 
 
 
l
e
t
 
m
u
t
 
r
o
u
t
e
s
 
=
 
0
;
 
 
 
 
f
o
r
 
&
(
i
d
,
 
r
e
q
u
e
s
t
)
 
i
n
 
&
m
o
v
e
r
s
 
{
        let alone = dummy.detached(|| {
            let request = sim
                .batched_request(id, request)
                .expect("the mover has a request");
            sim.batched_search(id, &request, &rules, &grid, counts, None, None, None)
        });
 
 
 
 
 
 
 
 
r
o
u
t
e
s
 
+
=
 
u
s
i
z
e
:
:
f
r
o
m
(
a
l
o
n
e
.
a
s
_
r
e
f
(
)
.
i
s
_
s
o
m
e
_
a
n
d
(
|
a
n
s
w
e
r
|
 
a
n
s
w
e
r
.
f
o
u
n
d
.
i
s
_
o
k
(
)
)
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
r
e
a
d
y
[
&
i
d
]
.
a
n
s
w
e
r
,
 
a
l
o
n
e
,
 
"
m
o
v
e
r
 
{
i
d
}
"
)
;
 
 
 
 
}
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
r
o
u
t
e
s
,
 
m
o
v
e
r
s
.
l
e
n
(
)
,
 
"
e
v
e
r
y
 
m
o
v
e
r
 
r
o
u
t
e
s
"
)
;
}
/
/
/
 
W
h
o
l
e
 
f
r
a
m
e
s
 
d
o
 
n
o
t
 
d
e
p
e
n
d
 
o
n
 
t
h
e
 
t
h
r
e
a
d
 
c
o
u
n
t
:
 
t
a
n
k
s
 
a
n
d
 
i
n
f
a
n
t
r
y
m
e
n
/
/
/
 
c
r
o
s
s
i
n
g
 
e
a
c
h
 
o
t
h
e
r
'
s
 
r
o
w
s
 
r
e
-
p
a
t
h
 
t
h
r
o
u
g
h
 
t
h
e
 
b
a
t
c
h
,
 
a
n
d
 
e
v
e
r
y
 
f
r
a
m
e
'
s
/
/
/
 
s
t
a
t
e
 
h
a
s
h
 
i
s
 
t
h
e
 
s
a
m
e
 
o
n
 
o
n
e
 
w
o
r
k
e
r
 
t
h
r
e
a
d
 
a
s
 
o
n
 
f
o
u
r
.
#
[
t
e
s
t
]
f
n
 
w
h
o
l
e
_
f
r
a
m
e
s
_
d
o
_
n
o
t
_
d
e
p
e
n
d
_
o
n
_
t
h
e
_
t
h
r
e
a
d
_
c
o
u
n
t
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
r
u
n
 
=
 
|
t
h
r
e
a
d
s
:
 
u
s
i
z
e
|
 
{
 
 
 
 
 
 
 
 
l
e
t
 
p
o
o
l
 
=
 
r
a
y
o
n
:
:
T
h
r
e
a
d
P
o
o
l
B
u
i
l
d
e
r
:
:
n
e
w
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
n
u
m
_
t
h
r
e
a
d
s
(
t
h
r
e
a
d
s
)
 
 
 
 
 
 
 
 
 
 
 
 
.
b
u
i
l
d
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
a
 
w
o
r
k
e
r
 
p
o
o
l
"
)
;
 
 
 
 
 
 
 
 
p
o
o
l
.
i
n
s
t
a
l
l
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
g
r
i
d
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
i
 
i
n
 
0
.
.
1
2
u
1
6
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
t
a
n
k
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
T
A
N
K
"
,
 
(
2
 
+
 
2
 
*
 
i
,
 
4
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
a
n
k
,
 
(
2
9
 
-
 
2
 
*
 
i
,
 
4
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
n
f
a
n
t
r
y
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
E
1
"
,
 
(
4
,
 
3
 
+
 
2
 
*
 
i
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
i
n
f
a
n
t
r
y
,
 
(
4
,
 
2
9
 
-
 
2
 
*
 
i
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
h
a
s
h
e
s
:
 
V
e
c
<
u
6
4
>
 
=
 
(
0
.
.
1
5
0
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
_
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
s
t
a
t
e
_
h
a
s
h
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
(
h
a
s
h
e
s
,
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
u
s
e
d
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
(
o
n
e
,
 
u
s
e
d
)
 
=
 
r
u
n
(
1
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
u
s
e
d
.
i
t
e
r
(
)
.
a
l
l
(
|
&
k
i
n
d
|
 
k
i
n
d
 
>
 
0
)
,
 
 
 
 
 
 
 
 
"
t
h
e
 
c
r
o
s
s
i
n
g
 
m
o
v
e
r
s
 
r
o
u
t
e
 
a
n
d
 
r
e
-
p
a
t
h
 
t
h
r
o
u
g
h
 
t
h
e
 
b
a
t
c
h
:
 
{
u
s
e
d
:
?
}
"
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
r
u
n
(
4
)
,
 
(
o
n
e
,
 
u
s
e
d
)
)
;
}
/
/
/
 
A
 
F
o
o
t
'
s
 
f
i
r
s
t
 
n
o
-
q
u
e
u
e
 
r
e
q
u
e
s
t
 
a
f
t
e
r
 
a
 
n
e
w
 
d
e
s
t
i
n
a
t
i
o
n
 
w
a
i
t
s
 
o
n
e
 
f
r
a
m
e
/
/
/
 
a
n
d
 
t
h
e
n
 
t
a
k
e
s
 
t
h
e
 
r
o
u
t
e
 
i
t
s
 
o
w
n
 
F
i
n
d
_
P
a
t
h
 
f
i
n
d
s
:
 
a
 
t
a
n
k
'
s
 
(
D
r
i
v
e
)
 
a
n
d
 
a
n
/
/
/
 
i
n
f
a
n
t
r
y
m
a
n
'
s
 
(
W
a
l
k
)
,
 
r
o
u
n
d
 
a
 
w
a
l
l
 
o
f
 
h
u
t
s
.
#
[
t
e
s
t
]
f
n
 
a
_
w
a
i
t
i
n
g
_
n
o
_
q
u
e
u
e
_
r
e
q
u
e
s
t
_
r
o
u
t
e
s
_
a
s
_
f
i
n
d
_
p
a
t
h
_
w
o
u
l
d
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
f
o
r
 
t
y
p
e
_
n
a
m
e
 
i
n
 
[
"
T
A
N
K
"
,
 
"
E
1
"
]
 
{
 
 
 
 
 
 
 
 
l
e
t
 
s
e
t
u
p
 
=
 
|
b
a
t
c
h
e
d
:
 
b
o
o
l
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
g
r
i
d
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
y
 
i
n
 
1
2
.
.
2
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
H
U
T
"
,
 
(
1
4
,
 
y
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
o
v
e
r
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
y
p
e
_
n
a
m
e
,
 
(
6
,
 
1
6
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
m
o
v
e
r
,
 
(
2
4
,
 
1
6
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
b
a
t
c
h
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
(
s
i
m
,
 
g
r
i
d
,
 
m
o
v
e
r
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
r
o
u
t
e
 
=
 
|
s
i
m
:
 
&
S
i
m
u
l
a
t
i
o
n
,
 
i
d
:
 
u
6
4
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
o
o
t
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
i
d
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
o
o
t
.
n
a
v
i
g
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
a
t
h
_
r
e
p
l
a
y
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
m
a
i
n
i
n
g
_
d
i
r
e
c
t
i
o
n
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
o
_
v
e
c
(
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
s
e
r
i
a
l
,
 
g
r
i
d
,
 
m
o
v
e
r
)
 
=
 
s
e
t
u
p
(
f
a
l
s
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
b
a
t
c
h
e
d
,
 
_
,
 
_
)
 
=
 
s
e
t
u
p
(
t
r
u
e
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
f
r
a
m
e
s
 
=
 
0
;
 
 
 
 
 
 
 
 
w
h
i
l
e
 
r
o
u
t
e
(
&
s
e
r
i
a
l
,
 
m
o
v
e
r
)
.
i
s
_
e
m
p
t
y
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
r
i
a
l
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
 
 
 
 
 
 
 
 
b
a
t
c
h
e
d
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
r
a
m
e
s
 
+
=
 
1
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
f
r
a
m
e
s
 
<
 
3
0
,
 
"
{
t
y
p
e
_
n
a
m
e
}
:
 
t
h
e
 
s
e
r
i
a
l
 
F
o
o
t
 
r
o
u
t
e
s
"
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
r
o
u
t
e
(
&
b
a
t
c
h
e
d
,
 
m
o
v
e
r
)
.
i
s
_
e
m
p
t
y
(
)
,
 
"
{
t
y
p
e
_
n
a
m
e
}
:
 
w
a
i
t
s
"
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
b
a
t
c
h
e
d
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
,
 
 
 
 
 
 
 
 
 
 
 
 
[
(
m
o
v
e
r
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
]
,
 
 
 
 
 
 
 
 
 
 
 
 
"
{
t
y
p
e
_
n
a
m
e
}
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
b
a
t
c
h
e
d
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
b
a
t
c
h
e
d
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
u
s
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
[
1
,
 
0
]
,
 
 
 
 
 
 
 
 
 
 
 
 
"
{
t
y
p
e
_
n
a
m
e
}
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
r
o
u
t
e
(
&
b
a
t
c
h
e
d
,
 
m
o
v
e
r
)
,
 
r
o
u
t
e
(
&
s
e
r
i
a
l
,
 
m
o
v
e
r
)
,
 
"
{
t
y
p
e
_
n
a
m
e
}
"
)
;
 
 
 
 
}
}
/
/
/
 
A
 
t
a
n
k
,
 
t
h
e
n
 
a
n
 
i
n
f
a
n
t
r
y
m
a
n
,
 
f
o
l
l
o
w
s
 
a
 
t
a
n
k
 
t
h
a
t
 
c
a
n
n
o
t
 
m
o
v
e
 
d
o
w
n
 
a
/
/
/
 
c
o
r
r
i
d
o
r
 
a
n
d
 
s
t
a
y
s
 
b
l
o
c
k
e
d
 
b
e
h
i
n
d
 
i
t
 
w
i
t
h
 
c
o
d
e
 
2
.
 
E
a
c
h
 
p
a
s
s
 
a
n
s
w
e
r
s
/
/
/
 
e
x
a
c
t
l
y
 
t
h
e
 
p
r
e
v
i
o
u
s
 
f
r
a
m
e
'
s
 
r
e
g
i
s
t
r
a
t
i
o
n
s
,
 
a
 
F
o
o
t
 
t
h
a
t
 
w
a
i
t
s
 
h
a
s
 
i
t
s
/
/
/
 
t
i
m
e
r
 
r
u
n
 
o
u
t
,
 
s
o
 
i
t
 
a
s
k
s
 
a
g
a
i
n
 
t
h
e
 
n
e
x
t
 
f
r
a
m
e
,
 
a
n
d
 
i
t
s
 
c
o
d
e
-
2
 
l
a
d
d
e
r
/
/
/
 
(
D
r
i
v
e
'
s
,
 
t
h
e
n
 
W
a
l
k
'
s
)
 
w
a
i
t
s
 
a
n
d
 
u
s
e
s
 
t
h
e
 
a
n
s
w
e
r
.
#
[
t
e
s
t
]
f
n
 
a
_
w
a
i
t
i
n
g
_
l
a
d
d
e
r
_
u
s
e
s
_
i
t
s
_
a
n
s
w
e
r
_
t
h
e
_
n
e
x
t
_
f
r
a
m
e
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
f
o
r
 
f
o
l
l
o
w
e
r
 
i
n
 
[
"
T
A
N
K
"
,
 
"
E
1
"
]
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
g
r
i
d
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
f
o
r
 
x
 
i
n
 
6
.
.
1
8
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
H
U
T
"
,
 
(
x
,
 
9
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
H
U
T
"
,
 
(
x
,
 
1
1
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
m
o
v
e
r
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
f
o
l
l
o
w
e
r
,
 
(
8
,
 
1
0
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
s
t
u
c
k
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
S
T
U
C
K
"
,
 
(
1
2
,
 
1
0
)
)
;
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
m
o
v
e
r
,
 
(
2
4
,
 
1
0
)
)
;
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
s
t
u
c
k
,
 
(
2
4
,
 
1
0
)
)
;
 
 
 
 
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
w
a
i
t
e
d
 
=
 
0
;
 
 
 
 
 
 
 
 
f
o
r
 
_
 
i
n
 
0
.
.
3
0
0
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
r
e
g
i
s
t
e
r
e
d
:
 
V
e
c
<
u
6
4
>
 
=
 
s
i
m
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
a
t
h
_
b
a
t
c
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
r
e
f
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
e
n
d
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
&
(
i
d
,
 
_
)
|
 
i
d
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
g
i
s
t
e
r
e
d
.
s
o
r
t
_
u
n
s
t
a
b
l
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
g
i
s
t
e
r
e
d
.
d
e
d
u
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
a
n
s
w
e
r
e
d
,
 
r
e
g
i
s
t
e
r
e
d
,
 
"
{
f
o
l
l
o
w
e
r
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
r
a
m
e
 
=
 
s
i
m
.
s
e
s
s
i
o
n
.
b
i
n
a
r
y
_
f
r
a
m
e
(
)
 
a
s
 
i
3
2
;
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
&
(
i
d
,
 
k
i
n
d
)
 
i
n
 
&
b
a
t
c
h
.
p
e
n
d
i
n
g
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
r
u
n
t
i
m
e
 
=
 
s
i
m
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
s
u
b
s
t
r
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
i
d
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
v
i
g
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
a
t
h
_
r
u
n
t
i
m
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
n
t
i
m
e
.
m
o
v
e
m
e
n
t
_
t
i
m
e
r
(
)
.
e
x
p
i
r
e
d
(
f
r
a
m
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
{
f
o
l
l
o
w
e
r
}
:
 
a
 
F
o
o
t
 
t
h
a
t
 
w
a
i
t
s
 
a
s
k
s
 
a
g
a
i
n
"
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
i
t
e
d
 
+
=
 
u
s
i
z
e
:
:
f
r
o
m
(
k
i
n
d
 
!
=
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
u
s
e
d
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
u
s
e
d
[
C
O
D
E
2
.
k
i
n
d
(
)
]
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
w
a
i
t
e
d
 
>
 
0
 
&
&
 
u
s
e
d
 
>
 
0
,
 
 
 
 
 
 
 
 
 
 
 
 
"
{
f
o
l
l
o
w
e
r
}
:
 
c
o
d
e
-
2
 
l
a
d
d
e
r
s
 
w
a
i
t
e
d
 
{
w
a
i
t
e
d
}
,
 
u
s
e
d
 
{
u
s
e
d
}
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
}
/
/
/
 
A
 
s
a
v
e
d
 
g
a
m
e
 
k
e
e
p
s
 
t
h
e
 
b
a
t
c
h
i
n
g
 
a
n
d
 
t
h
e
 
F
o
o
t
s
 
w
a
i
t
i
n
g
 
f
o
r
 
t
h
e
 
n
e
x
t
/
/
/
 
f
r
a
m
e
'
s
 
b
a
t
c
h
;
 
t
h
i
s
 
f
r
a
m
e
'
s
 
a
n
s
w
e
r
s
 
a
r
e
 
n
o
t
 
s
a
v
e
d
.
#
[
t
e
s
t
]
f
n
 
r
e
g
i
s
t
r
a
t
i
o
n
s
_
s
u
r
v
i
v
e
_
a
_
s
a
v
e
_
a
n
d
_
a
n
s
w
e
r
s
_
d
o
_
n
o
t
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
[
t
a
n
k
,
 
i
n
f
a
n
t
r
y
]
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
C
O
D
E
2
 
 
 
 
)
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
i
n
f
a
n
t
r
y
,
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
)
)
;
 
 
 
 
l
e
t
 
b
y
t
e
s
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
s
a
v
e
(
&
s
i
m
,
 
0
,
 
0
,
 
"
p
a
t
h
_
b
a
t
c
h
"
,
 
0
)
;
 
 
 
 
l
e
t
 
r
e
s
t
o
r
e
d
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
l
o
a
d
(
&
b
y
t
e
s
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
t
h
e
 
s
a
v
e
 
l
o
a
d
s
"
)
 
 
 
 
 
 
 
 
.
s
i
m
;
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
r
e
s
t
o
r
e
d
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
e
x
p
e
c
t
(
"
s
t
i
l
l
 
b
a
t
c
h
i
n
g
"
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
p
e
n
d
i
n
g
,
 
[
(
i
n
f
a
n
t
r
y
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
]
)
;
 
 
 
 
a
s
s
e
r
t
!
(
b
a
t
c
h
.
r
e
a
d
y
.
i
s
_
e
m
p
t
y
(
)
)
;
 
 
 
 
l
e
t
 
s
e
r
i
a
l
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
s
a
v
e
(
&
a
r
e
n
a
(
&
r
u
l
e
s
)
.
0
,
 
0
,
 
0
,
 
"
s
e
r
i
a
l
"
,
 
0
)
;
 
 
 
 
l
e
t
 
s
e
r
i
a
l
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
l
o
a
d
(
&
s
e
r
i
a
l
)
.
e
x
p
e
c
t
(
"
t
h
e
 
s
a
v
e
 
l
o
a
d
s
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
s
e
r
i
a
l
.
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
i
s
_
n
o
n
e
(
)
,
 
 
 
 
 
 
 
 
"
a
 
s
e
r
i
a
l
 
g
a
m
e
 
s
t
a
y
s
 
s
e
r
i
a
l
"
 
 
 
 
)
;
}
/
/
/
 
A
 
p
a
s
s
'
s
 
a
n
s
w
e
r
s
 
e
x
p
i
r
e
 
w
i
t
h
 
i
t
,
 
s
o
 
a
 
r
e
q
u
e
s
t
 
m
a
d
e
 
b
e
t
w
e
e
n
 
l
i
v
e
 
o
b
j
e
c
t
/
/
/
 
p
a
s
s
e
s
 
w
a
i
t
s
 
f
o
r
 
t
h
e
 
n
e
x
t
 
b
a
t
c
h
,
 
a
s
 
i
t
 
w
o
u
l
d
 
a
f
t
e
r
 
a
 
s
a
v
e
 
a
n
d
 
l
o
a
d
.
#
[
t
e
s
t
]
f
n
 
a
n
s
w
e
r
s
_
e
x
p
i
r
e
_
w
i
t
h
_
t
h
e
i
r
_
p
a
s
s
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
[
t
a
n
k
,
 
_
]
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
s
i
m
 
 
 
 
 
 
 
 
.
p
a
t
h
_
g
r
i
d
_
s
n
a
p
s
h
o
t
(
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
g
r
i
d
|
 
(
*
g
r
i
d
)
.
c
l
o
n
e
(
)
)
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
C
O
D
E
2
 
 
 
 
)
)
;
 
 
 
 
s
i
m
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
a
n
s
w
e
r
e
d
,
 
[
t
a
n
k
]
,
 
"
t
h
e
 
p
a
s
s
 
a
n
s
w
e
r
e
d
 
t
h
e
 
t
a
n
k
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
b
a
t
c
h
.
r
e
a
d
y
.
i
s
_
e
m
p
t
y
(
)
,
 
"
i
t
s
 
a
n
s
w
e
r
s
 
e
x
p
i
r
e
d
 
w
i
t
h
 
i
t
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
"
a
 
r
e
q
u
e
s
t
 
b
e
t
w
e
e
n
 
p
a
s
s
e
s
 
w
a
i
t
s
"
 
 
 
 
)
;
}
/
/
/
 
T
h
r
o
u
g
h
 
i
t
s
 
r
e
q
u
e
s
t
s
 
a
 
F
o
o
t
 
s
e
a
r
c
h
e
s
 
a
t
 
m
o
s
t
 
o
n
c
e
 
a
 
f
r
a
m
e
,
 
a
n
d
 
o
n
l
y
 
w
h
e
n
/
/
/
 
t
h
e
 
p
a
s
s
 
a
n
s
w
e
r
e
d
 
i
t
:
 
i
t
s
 
f
i
r
s
t
 
r
e
q
u
e
s
t
 
c
l
a
i
m
s
 
t
h
e
 
a
n
s
w
e
r
 
a
n
d
 
a
n
y
 
l
a
t
e
r
/
/
/
 
o
n
e
 
t
h
a
t
 
f
r
a
m
e
 
w
a
i
t
s
,
 
a
s
 
d
o
e
s
 
e
v
e
r
y
 
r
e
q
u
e
s
t
 
o
f
 
a
 
F
o
o
t
 
t
h
e
 
p
a
s
s
 
d
i
d
 
n
o
t
/
/
/
 
a
n
s
w
e
r
.
 
O
f
 
a
 
F
o
o
t
'
s
 
r
e
g
i
s
t
r
a
t
i
o
n
s
 
i
n
 
a
 
f
r
a
m
e
,
 
t
h
e
 
l
a
t
e
s
t
 
i
s
 
a
n
s
w
e
r
e
d
.
#
[
t
e
s
t
]
f
n
 
a
_
f
o
o
t
s
_
f
i
r
s
t
_
r
e
q
u
e
s
t
_
i
n
_
a
_
f
r
a
m
e
_
c
l
a
i
m
s
_
i
t
s
_
a
n
s
w
e
r
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
[
t
a
n
k
,
 
i
n
f
a
n
t
r
y
]
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
)
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
!
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
"
t
h
e
 
f
i
r
s
t
 
r
e
q
u
e
s
t
 
s
e
a
r
c
h
e
s
"
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
 
 
 
 
C
O
D
E
2
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
"
a
 
l
a
t
e
r
 
o
n
e
 
w
a
i
t
s
"
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
i
n
f
a
n
t
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
"
a
n
 
u
n
a
n
s
w
e
r
e
d
 
F
o
o
t
 
w
a
i
t
s
"
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
,
 
 
 
 
 
 
 
 
[
(
t
a
n
k
,
 
C
O
D
E
2
)
,
 
(
i
n
f
a
n
t
r
y
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
]
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
)
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
s
l
o
t
 
=
 
&
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
r
e
a
d
y
[
&
t
a
n
k
]
;
 
 
 
 
a
s
s
e
r
t
!
(
s
l
o
t
.
a
n
s
w
e
r
.
i
s
_
s
o
m
e
(
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
l
o
t
.
r
e
q
u
e
s
t
,
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
,
 
 
 
 
 
 
 
 
"
t
h
e
 
l
a
t
e
s
t
 
r
e
g
i
s
t
r
a
t
i
o
n
 
s
t
a
n
d
s
"
 
 
 
 
)
;
}
/
/
/
 
A
n
 
i
n
f
a
n
t
r
y
m
a
n
'
s
 
n
o
-
q
u
e
u
e
 
r
e
q
u
e
s
t
 
w
a
i
t
s
 
f
o
r
 
t
h
e
 
b
a
t
c
h
 
a
n
d
 
d
o
e
s
 
w
h
a
t
 
t
h
e
/
/
/
 
t
i
m
e
r
-
r
u
n
n
i
n
g
 
b
r
a
n
c
h
 
d
o
e
s
:
 
t
h
e
 
o
w
n
e
r
'
s
 
v
t
+
0
x
5
4
8
 
c
l
e
a
r
s
 
i
t
s
 
w
a
l
k
i
n
g
 
D
o
i
n
g
/
/
/
 
(
0
x
7
5
A
F
5
7
.
.
0
x
7
5
A
F
5
F
)
.
 
N
e
x
t
 
f
r
a
m
e
 
i
t
 
r
o
u
t
e
s
 
w
i
t
h
 
t
h
e
 
a
n
s
w
e
r
,
 
a
n
d
 
w
h
e
n
 
i
t
s
/
/
/
 
n
e
x
t
 
c
e
l
l
 
t
h
e
n
 
r
e
f
u
s
e
s
 
i
t
 
(
c
o
d
e
 
7
)
,
 
t
h
e
 
a
d
m
i
s
s
i
o
n
 
r
e
t
r
y
 
c
l
e
a
r
s
 
t
h
e
 
p
a
t
h
/
/
/
 
a
n
d
 
e
x
p
i
r
e
s
 
+
6
4
0
,
 
a
n
d
 
t
h
e
 
r
e
t
r
y
'
s
 
r
e
c
u
r
s
i
o
n
 
w
a
i
t
s
 
f
o
r
 
t
h
e
 
b
a
t
c
h
 
a
f
t
e
r
,
/
/
/
 
w
h
o
s
e
 
a
n
s
w
e
r
 
t
h
e
 
r
e
p
e
a
t
e
d
 
r
e
q
u
e
s
t
 
t
a
k
e
s
,
 
r
e
s
u
m
i
n
g
 
w
i
t
h
 
t
h
e
 
r
e
t
r
y
 
s
p
e
n
t
.
#
[
t
e
s
t
]
f
n
 
a
_
r
e
f
u
s
e
d
_
w
a
l
k
_
r
e
t
r
y
_
w
a
i
t
s
_
f
o
r
_
t
h
e
_
n
e
x
t
_
b
a
t
c
h
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
r
o
u
t
e
 
=
 
|
s
i
m
:
 
&
S
i
m
u
l
a
t
i
o
n
,
 
i
d
:
 
u
6
4
|
 
{
 
 
 
 
 
 
 
 
l
e
t
 
f
o
o
t
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
i
d
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
f
o
o
t
.
n
a
v
i
g
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
p
a
t
h
_
r
e
p
l
a
y
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
m
a
i
n
i
n
g
_
d
i
r
e
c
t
i
o
n
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
t
o
_
v
e
c
(
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
[
_
,
 
i
n
f
a
n
t
r
y
]
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
l
e
t
 
r
u
n
 
=
 
|
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
,
 
r
e
q
u
e
s
t
:
 
&
m
u
t
 
F
o
o
t
P
a
t
h
R
e
q
u
e
s
t
|
 
{
 
 
 
 
 
 
 
 
s
i
m
.
s
u
b
s
t
r
a
t
e
 
 
 
 
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
_
m
u
t
(
i
n
f
a
n
t
r
y
)
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
i
s
s
i
o
n
_
l
e
a
f
 
 
 
 
 
 
 
 
 
 
 
 
.
s
e
t
_
i
n
f
a
n
t
r
y
_
d
o
i
n
g
_
v
e
r
i
f
i
e
d
(
3
)
 
 
 
 
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
s
i
m
.
r
u
n
_
f
o
o
t
_
p
a
t
h
_
r
e
q
u
e
s
t
(
r
e
q
u
e
s
t
,
 
&
r
u
l
e
s
,
 
N
o
n
e
,
 
&
m
u
t
 
F
r
a
m
e
E
f
f
e
c
t
s
:
:
d
e
f
a
u
l
t
(
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
t
h
e
 
r
e
q
u
e
s
t
 
r
u
n
s
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
e
n
t
i
t
y
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
i
n
f
a
n
t
r
y
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
e
n
t
i
t
y
.
m
i
s
s
i
o
n
_
l
e
a
f
.
a
s
_
i
n
f
a
n
t
r
y
(
)
.
u
n
w
r
a
p
(
)
.
d
o
i
n
g
(
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
m
u
t
 
r
e
q
u
e
s
t
 
=
 
s
i
m
.
n
o
_
q
u
e
u
e
_
r
e
q
u
e
s
t
(
i
n
f
a
n
t
r
y
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
r
u
n
(
&
m
u
t
 
s
i
m
,
 
&
m
u
t
 
r
e
q
u
e
s
t
)
,
 
 
 
 
 
 
 
 
-
1
,
 
 
 
 
 
 
 
 
"
t
h
e
 
w
a
i
t
i
n
g
 
r
e
q
u
e
s
t
 
c
l
e
a
r
s
 
D
o
i
n
g
"
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
,
 
 
 
 
 
 
 
 
[
(
i
n
f
a
n
t
r
y
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
]
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
!
(
r
o
u
t
e
(
&
s
i
m
,
 
i
n
f
a
n
t
r
y
)
.
i
s
_
e
m
p
t
y
(
)
,
 
"
t
h
e
 
r
e
q
u
e
s
t
 
w
a
i
t
e
d
"
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
r
u
n
(
&
m
u
t
 
s
i
m
,
 
&
m
u
t
 
r
e
q
u
e
s
t
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
u
s
e
d
,
 
[
1
,
 
0
]
)
;
 
 
 
 
a
s
s
e
r
t
!
(
!
r
o
u
t
e
(
&
s
i
m
,
 
i
n
f
a
n
t
r
y
)
.
i
s
_
e
m
p
t
y
(
)
,
 
"
t
h
e
 
a
n
s
w
e
r
 
r
o
u
t
e
s
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
!
r
e
q
u
e
s
t
.
w
a
l
k
_
r
e
t
r
y
_
s
p
e
n
t
(
)
)
;
 
 
 
 
l
e
t
 
c
a
n
d
i
d
a
t
e
 
=
 
r
e
q
u
e
s
t
.
d
e
s
t
i
n
a
t
i
o
n
;
 
 
 
 
l
e
t
 
m
u
t
 
r
e
c
u
r
s
i
o
n
 
=
 
s
i
m
 
 
 
 
 
 
 
 
.
r
e
p
l
a
y
_
w
a
l
k
_
a
d
m
i
s
s
i
o
n
_
r
e
s
p
o
n
s
e
(
i
n
f
a
n
t
r
y
,
 
t
r
u
e
,
 
c
a
n
d
i
d
a
t
e
,
 
7
,
 
&
r
u
l
e
s
,
 
N
o
n
e
)
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
c
o
d
e
 
7
 
r
e
t
r
i
e
s
 
o
n
c
e
"
)
;
 
 
 
 
r
u
n
(
&
m
u
t
 
s
i
m
,
 
&
m
u
t
 
r
e
c
u
r
s
i
o
n
)
;
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
p
e
n
d
i
n
g
,
 
[
(
i
n
f
a
n
t
r
y
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
R
e
t
r
y
R
e
c
u
r
s
i
o
n
)
]
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
u
s
e
d
,
 
[
1
,
 
0
]
,
 
"
t
h
e
 
r
e
c
u
r
s
i
o
n
 
d
i
d
 
n
o
t
 
s
e
a
r
c
h
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
r
o
u
t
e
(
&
s
i
m
,
 
i
n
f
a
n
t
r
y
)
.
i
s
_
e
m
p
t
y
(
)
,
 
 
 
 
 
 
 
 
"
t
h
e
 
r
e
t
r
y
 
c
l
e
a
r
e
d
 
t
h
e
 
p
a
t
h
"
 
 
 
 
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
m
u
t
 
r
e
p
e
a
t
e
d
 
=
 
s
i
m
.
n
o
_
q
u
e
u
e
_
r
e
q
u
e
s
t
(
i
n
f
a
n
t
r
y
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
r
u
n
(
&
m
u
t
 
s
i
m
,
 
&
m
u
t
 
r
e
p
e
a
t
e
d
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
u
s
e
d
,
 
[
2
,
 
0
]
)
;
 
 
 
 
a
s
s
e
r
t
!
(
!
r
o
u
t
e
(
&
s
i
m
,
 
i
n
f
a
n
t
r
y
)
.
i
s
_
e
m
p
t
y
(
)
,
 
"
t
h
e
 
n
e
x
t
 
a
n
s
w
e
r
 
r
o
u
t
e
s
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
r
e
p
e
a
t
e
d
.
w
a
l
k
_
r
e
t
r
y
_
s
p
e
n
t
(
)
,
 
 
 
 
 
 
 
 
"
a
n
d
 
r
e
s
u
m
e
s
 
a
s
 
t
h
e
 
r
e
c
u
r
s
i
o
n
,
 
w
i
t
h
 
t
h
e
 
r
e
t
r
y
 
s
p
e
n
t
"
 
 
 
 
)
;
}
/
/
/
 
T
h
r
e
e
 
i
n
f
a
n
t
r
y
m
e
n
 
h
o
l
d
 
s
p
o
t
s
 
2
 
t
o
 
4
 
o
f
 
(
1
2
,
1
0
)
,
 
a
n
d
 
a
 
f
o
u
r
t
h
 
o
n
e
 
c
e
l
l
/
/
/
 
s
o
u
t
h
-
e
a
s
t
 
i
s
 
s
e
n
t
 
t
h
e
r
e
.
 
I
t
s
 
s
t
e
p
 
i
s
 
r
e
f
u
s
e
d
 
(
c
o
d
e
 
6
)
,
 
a
n
d
 
t
h
e
 
r
e
t
r
y
'
s
/
/
/
 
r
e
c
u
r
s
i
o
n
,
 
r
e
f
u
s
e
d
 
a
g
a
i
n
 
w
i
t
h
i
n
 
C
l
o
s
e
E
n
o
u
g
h
 
o
f
 
t
h
e
 
d
e
s
t
i
n
a
t
i
o
n
,
 
s
t
o
p
s
 
i
t
/
/
/
 
(
`
W
a
l
k
L
o
c
o
m
o
t
i
o
n
C
l
a
s
s
:
:
P
r
o
c
e
s
s
`
 
0
x
7
5
A
E
C
0
,
 
c
o
d
e
-
6
 
a
r
m
 
0
x
7
5
B
6
A
F
.
.
0
x
7
5
B
8
3
6
)
.
/
/
/
 
B
a
t
c
h
e
d
,
 
t
h
e
 
r
e
c
u
r
s
i
o
n
 
w
a
i
t
s
 
a
 
f
r
a
m
e
 
a
n
d
 
i
t
s
 
a
n
s
w
e
r
 
r
e
s
u
m
e
s
 
w
i
t
h
 
t
h
e
 
r
e
t
r
y
/
/
/
 
s
p
e
n
t
,
 
s
o
 
t
h
e
 
F
o
o
t
 
s
t
o
p
s
 
a
 
f
r
a
m
e
 
l
a
t
e
r
 
i
n
s
t
e
a
d
 
o
f
 
r
e
t
r
y
i
n
g
 
e
v
e
r
y
 
f
r
a
m
e
.
#
[
t
e
s
t
]
f
n
 
a
_
w
a
l
k
e
r
_
r
e
f
u
s
e
d
_
b
y
_
a
_
f
u
l
l
_
c
e
l
l
_
n
e
a
r
_
i
t
s
_
d
e
s
t
i
n
a
t
i
o
n
_
s
t
o
p
s
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
f
o
r
 
b
a
t
c
h
e
d
 
i
n
 
[
f
a
l
s
e
,
 
t
r
u
e
]
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
g
r
i
d
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
s
p
o
t
s
 
=
 
s
t
d
:
:
c
o
l
l
e
c
t
i
o
n
s
:
:
B
T
r
e
e
S
e
t
:
:
n
e
w
(
)
;
 
 
 
 
 
 
 
 
f
o
r
 
_
 
i
n
 
0
.
.
3
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
d
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
E
1
"
,
 
(
1
2
,
 
1
0
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
p
o
t
s
.
i
n
s
e
r
t
(
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
i
d
)
.
u
n
w
r
a
p
(
)
.
s
u
b
_
c
e
l
l
(
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
s
p
o
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
s
t
d
:
:
c
o
l
l
e
c
t
i
o
n
s
:
:
B
T
r
e
e
S
e
t
:
:
f
r
o
m
(
[
S
o
m
e
(
2
)
,
 
S
o
m
e
(
3
)
,
 
S
o
m
e
(
4
)
]
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
o
u
r
t
h
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
E
1
"
,
 
(
1
3
,
 
1
1
)
)
;
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
f
o
u
r
t
h
,
 
(
1
2
,
 
1
0
)
)
;
 
 
 
 
 
 
 
 
i
f
 
b
a
t
c
h
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
_
 
i
n
 
0
.
.
8
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
f
o
o
t
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
f
o
u
r
t
h
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
f
o
o
t
.
n
a
v
i
g
a
t
i
o
n
.
n
a
v
_
c
o
m
(
)
,
 
N
o
n
e
,
 
"
b
a
t
c
h
e
d
:
 
{
b
a
t
c
h
e
d
}
"
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
s
u
p
e
r
:
:
s
u
p
e
r
:
:
m
o
t
i
o
n
_
q
u
e
r
y
:
:
i
s
_
m
o
v
i
n
g
(
f
o
o
t
)
,
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
f
a
l
s
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
b
a
t
c
h
e
d
:
 
{
b
a
t
c
h
e
d
}
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
}
/
/
/
 
A
 
r
e
c
u
r
s
i
o
n
 
t
h
e
 
c
a
p
 
l
e
a
v
e
s
 
o
u
t
 
s
t
a
y
s
 
o
n
e
:
 
t
h
e
 
F
o
o
t
'
s
 
n
o
-
q
u
e
u
e
/
/
/
 
r
e
g
i
s
t
r
a
t
i
o
n
 
n
e
x
t
 
f
r
a
m
e
 
r
e
p
e
a
t
s
 
i
t
,
 
a
 
r
e
t
r
y
'
s
 
o
r
 
t
h
e
 
s
e
c
o
n
d
 
s
t
a
g
e
'
s
/
/
/
 
s
t
r
a
i
g
h
t
 
r
e
-
e
n
t
r
y
 
w
i
t
h
 
i
t
s
 
a
r
g
u
m
e
n
t
 
2
.
 
T
h
e
 
l
e
f
t
-
o
u
t
 
r
e
c
u
r
s
i
o
n
s
 
a
r
e
 
s
a
v
e
d
/
/
/
 
a
n
d
 
h
a
s
h
e
d
.
#
[
t
e
s
t
]
f
n
 
a
_
l
e
f
t
_
o
u
t
_
r
e
c
u
r
s
i
o
n
_
s
t
a
y
s
_
o
n
e
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
_
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
l
e
t
 
r
e
e
n
t
r
y
 
=
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
S
t
r
a
i
g
h
t
R
e
e
n
t
r
y
 
{
 
a
l
l
o
w
_
r
e
t
r
y
:
 
t
r
u
e
 
}
;
 
 
 
 
/
/
 
I
d
s
 
n
o
 
o
b
j
e
c
t
 
h
o
l
d
s
:
 
e
a
c
h
 
s
e
a
r
c
h
 
f
i
n
d
s
 
n
o
 
r
e
q
u
e
s
t
 
t
o
 
a
n
s
w
e
r
.
 
 
 
 
l
e
t
 
(
f
i
r
s
t
,
 
e
n
d
)
 
=
 
(
1
_
0
0
0
_
0
0
0
,
 
1
_
0
0
0
_
0
0
0
 
+
 
S
E
A
R
C
H
E
S
_
P
E
R
_
P
A
S
S
 
a
s
 
u
6
4
 
+
 
2
)
;
 
 
 
 
l
e
t
 
d
e
f
e
r
 
=
 
|
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
,
 
i
d
,
 
r
e
q
u
e
s
t
|
 
{
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
q
u
e
s
t
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
;
 
 
 
 
f
o
r
 
i
d
 
i
n
 
f
i
r
s
t
.
.
e
n
d
 
-
 
1
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
d
e
f
e
r
(
&
m
u
t
 
s
i
m
,
 
i
d
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
R
e
t
r
y
R
e
c
u
r
s
i
o
n
)
)
;
 
 
 
 
}
 
 
 
 
a
s
s
e
r
t
!
(
d
e
f
e
r
(
&
m
u
t
 
s
i
m
,
 
e
n
d
 
-
 
1
,
 
r
e
e
n
t
r
y
)
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
l
e
f
t
_
o
u
t
 
=
 
B
T
r
e
e
M
a
p
:
:
f
r
o
m
(
[
 
 
 
 
 
 
 
 
(
e
n
d
 
-
 
2
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
R
e
t
r
y
R
e
c
u
r
s
i
o
n
)
,
 
 
 
 
 
 
 
 
(
e
n
d
 
-
 
1
,
 
r
e
e
n
t
r
y
)
,
 
 
 
 
]
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
l
e
f
t
_
o
u
t
_
r
e
c
u
r
s
i
o
n
s
,
 
 
 
 
 
 
 
 
l
e
f
t
_
o
u
t
 
 
 
 
)
;
 
 
 
 
l
e
t
 
b
y
t
e
s
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
s
a
v
e
(
&
s
i
m
,
 
0
,
 
0
,
 
"
w
a
l
k
_
r
e
t
r
y
_
l
e
f
t
_
o
u
t
"
,
 
0
)
;
 
 
 
 
l
e
t
 
r
e
s
t
o
r
e
d
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
l
o
a
d
(
&
b
y
t
e
s
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
t
h
e
 
s
a
v
e
 
l
o
a
d
s
"
)
 
 
 
 
 
 
 
 
.
s
i
m
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
r
e
s
t
o
r
e
d
.
p
a
t
h
_
b
a
t
c
h
.
u
n
w
r
a
p
(
)
.
l
e
f
t
_
o
u
t
_
r
e
c
u
r
s
i
o
n
s
,
 
l
e
f
t
_
o
u
t
)
;
 
 
 
 
l
e
t
 
h
a
s
h
 
=
 
s
i
m
.
s
t
a
t
e
_
h
a
s
h
(
)
;
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
b
a
t
c
h
.
l
e
f
t
_
o
u
t
_
r
e
c
u
r
s
i
o
n
s
.
c
l
e
a
r
(
)
;
 
 
 
 
a
s
s
e
r
t
_
n
e
!
(
s
i
m
.
s
t
a
t
e
_
h
a
s
h
(
)
,
 
h
a
s
h
,
 
"
t
h
e
 
l
e
f
t
-
o
u
t
 
r
e
c
u
r
s
i
o
n
s
 
a
r
e
 
h
a
s
h
e
d
"
)
;
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
b
a
t
c
h
.
l
e
f
t
_
o
u
t
_
r
e
c
u
r
s
i
o
n
s
 
=
 
l
e
f
t
_
o
u
t
.
c
l
o
n
e
(
)
;
 
 
 
 
b
a
t
c
h
 
 
 
 
 
 
 
 
.
l
e
f
t
_
o
u
t
_
r
e
c
u
r
s
i
o
n
s
 
 
 
 
 
 
 
 
.
i
n
s
e
r
t
(
e
n
d
 
-
 
1
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
R
e
t
r
y
R
e
c
u
r
s
i
o
n
)
;
 
 
 
 
a
s
s
e
r
t
_
n
e
!
(
s
i
m
.
s
t
a
t
e
_
h
a
s
h
(
)
,
 
h
a
s
h
,
 
"
a
n
d
 
s
o
 
a
r
e
 
t
h
e
i
r
 
a
r
g
u
m
e
n
t
s
"
)
;
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
.
l
e
f
t
_
o
u
t
_
r
e
c
u
r
s
i
o
n
s
 
=
 
l
e
f
t
_
o
u
t
;
 
 
 
 
s
i
m
.
f
i
n
i
s
h
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
f
o
r
 
i
d
 
i
n
 
[
e
n
d
 
-
 
2
,
 
e
n
d
 
-
 
1
,
 
f
i
r
s
t
]
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
d
e
f
e
r
(
&
m
u
t
 
s
i
m
,
 
i
d
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
)
;
 
 
 
 
}
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
,
 
 
 
 
 
 
 
 
[
 
 
 
 
 
 
 
 
 
 
 
 
(
e
n
d
 
-
 
2
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
R
e
t
r
y
R
e
c
u
r
s
i
o
n
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
e
n
d
 
-
 
1
,
 
r
e
e
n
t
r
y
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
f
i
r
s
t
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
 
 
 
 
 
 
 
 
]
 
 
 
 
)
;
}
/
/
/
 
D
r
i
v
e
'
s
 
n
o
-
q
u
e
u
e
 
a
r
m
 
i
n
 
a
 
r
e
t
r
y
 
r
e
c
u
r
s
i
o
n
 
(
P
r
o
c
e
s
s
_
M
o
v
e
m
e
n
t
(
0
,
 
0
)
)
 
w
a
i
t
s
/
/
/
 
t
h
e
 
s
a
m
e
 
w
a
y
,
 
a
s
 
a
 
r
e
t
r
y
 
r
e
c
u
r
s
i
o
n
:
 
w
i
t
h
o
u
t
 
a
n
 
a
n
s
w
e
r
,
 
a
n
d
 
a
f
t
e
r
 
t
h
e
 
o
u
t
e
r
/
/
/
 
c
a
l
l
 
t
o
o
k
 
t
h
e
 
f
r
a
m
e
'
s
.
#
[
t
e
s
t
]
f
n
 
a
_
d
r
i
v
e
_
r
e
t
r
y
_
r
e
c
u
r
s
i
o
n
_
w
a
i
t
s
_
a
f
t
e
r
_
t
h
e
_
f
r
a
m
e
s
_
a
n
s
w
e
r
(
)
 
{
 
 
 
 
u
s
e
 
s
u
p
e
r
:
:
s
u
p
e
r
:
:
t
r
a
c
k
_
f
r
e
s
h
:
:
P
r
o
c
e
s
s
M
o
v
e
m
e
n
t
A
r
g
s
;
 
 
 
 
u
s
e
 
s
u
p
e
r
:
:
s
u
p
e
r
:
:
t
r
a
c
k
_
p
r
o
c
e
s
s
:
:
T
r
a
c
k
F
a
m
i
l
y
;
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
[
t
a
n
k
,
 
_
]
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
l
e
t
 
r
e
t
r
y
 
=
 
P
r
o
c
e
s
s
M
o
v
e
m
e
n
t
A
r
g
s
 
{
 
 
 
 
 
 
 
 
a
l
l
o
w
_
r
e
t
r
y
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
f
o
r
c
e
_
s
i
n
g
l
e
:
 
f
a
l
s
e
,
 
 
 
 
}
;
 
 
 
 
l
e
t
 
p
r
o
c
e
s
s
 
=
 
|
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
,
 
a
r
g
s
|
 
{
 
 
 
 
 
 
 
 
s
i
m
.
r
u
n
_
t
r
a
c
k
_
p
r
o
c
e
s
s
_
m
o
v
e
m
e
n
t
(
 
 
 
 
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
 
 
 
 
T
r
a
c
k
F
a
m
i
l
y
:
:
D
r
i
v
e
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
g
s
,
 
 
 
 
 
 
 
 
 
 
 
 
&
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
F
r
a
m
e
E
f
f
e
c
t
s
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
P
r
o
c
e
s
s
_
M
o
v
e
m
e
n
t
 
r
u
n
s
"
)
;
 
 
 
 
}
;
 
 
 
 
p
r
o
c
e
s
s
(
&
m
u
t
 
s
i
m
,
 
r
e
t
r
y
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
,
 
 
 
 
 
 
 
 
[
(
t
a
n
k
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
R
e
t
r
y
R
e
c
u
r
s
i
o
n
)
]
,
 
 
 
 
 
 
 
 
"
w
i
t
h
o
u
t
 
a
n
 
a
n
s
w
e
r
 
t
h
e
 
r
e
c
u
r
s
i
o
n
 
w
a
i
t
s
"
 
 
 
 
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
p
r
o
c
e
s
s
(
&
m
u
t
 
s
i
m
,
 
P
r
o
c
e
s
s
M
o
v
e
m
e
n
t
A
r
g
s
:
:
O
U
T
E
R
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
u
s
e
d
,
 
[
1
,
 
0
]
)
;
 
 
 
 
/
/
 
T
h
e
 
r
e
t
r
y
'
s
 
o
w
n
 
p
r
e
p
a
r
a
t
i
o
n
:
 
n
o
 
p
a
t
h
 
l
e
f
t
 
a
n
d
 
t
h
e
 
t
i
m
e
r
 
r
u
n
 
o
u
t
.
 
 
 
 
l
e
t
 
f
r
a
m
e
 
=
 
s
i
m
.
s
e
s
s
i
o
n
.
b
i
n
a
r
y
_
f
r
a
m
e
(
)
;
 
 
 
 
l
e
t
 
f
o
o
t
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
_
m
u
t
(
t
a
n
k
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
f
o
o
t
.
n
a
v
i
g
a
t
i
o
n
 
 
 
 
 
 
 
 
.
p
a
t
h
_
r
e
p
l
a
y
_
m
u
t
(
)
 
 
 
 
 
 
 
 
.
s
e
t
_
d
i
r
e
c
t
i
o
n
s
_
f
o
r
_
t
e
s
t
(
V
e
c
:
:
n
e
w
(
)
)
;
 
 
 
 
f
o
o
t
.
n
a
v
i
g
a
t
i
o
n
.
p
a
t
h
_
r
u
n
t
i
m
e
_
m
u
t
(
)
.
s
t
a
r
t
_
m
o
v
e
m
e
n
t
(
f
r
a
m
e
,
 
0
)
;
 
 
 
 
p
r
o
c
e
s
s
(
&
m
u
t
 
s
i
m
,
 
r
e
t
r
y
)
;
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
b
a
t
c
h
.
p
e
n
d
i
n
g
.
l
a
s
t
(
)
,
 
 
 
 
 
 
 
 
S
o
m
e
(
&
(
t
a
n
k
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
R
e
t
r
y
R
e
c
u
r
s
i
o
n
)
)
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
u
s
e
d
,
 
[
1
,
 
0
]
,
 
"
t
h
e
 
r
e
c
u
r
s
i
o
n
 
d
i
d
 
n
o
t
 
s
e
a
r
c
h
"
)
;
}
/
/
/
 
T
h
e
 
r
e
q
u
e
s
t
 
t
h
a
t
 
t
a
k
e
s
 
a
 
D
r
i
v
e
 
r
e
t
r
y
 
r
e
c
u
r
s
i
o
n
'
s
 
a
n
s
w
e
r
 
r
e
s
u
m
e
s
 
w
i
t
h
 
t
h
e
/
/
/
 
r
e
t
r
y
 
s
p
e
n
t
.
 
A
n
 
e
n
e
m
y
 
t
h
a
t
 
t
a
k
e
s
 
t
h
e
 
r
o
u
t
e
'
s
 
f
i
r
s
t
 
c
e
l
l
 
a
f
t
e
r
 
t
h
e
 
s
e
a
r
c
h
/
/
/
 
r
e
f
u
s
e
s
 
t
h
e
 
u
n
a
r
m
e
d
 
t
a
n
k
 
(
c
o
d
e
 
7
,
 
U
n
i
t
 
0
x
0
0
7
3
F
B
7
1
.
.
0
x
0
0
7
3
F
B
9
0
)
,
 
a
n
d
 
w
i
t
h
/
/
/
 
t
h
e
 
r
e
t
r
y
 
s
p
e
n
t
 
i
t
 
s
t
o
p
s
 
(
0
x
4
B
3
C
2
6
.
.
0
x
4
B
3
C
6
2
)
 
i
n
s
t
e
a
d
 
o
f
 
r
e
t
r
y
i
n
g
 
a
g
a
i
n
/
/
/
 
(
0
x
4
B
3
B
F
6
.
.
0
x
4
B
3
C
2
1
,
 
t
h
e
n
 
0
x
4
B
4
5
4
1
)
.
#
[
t
e
s
t
]
f
n
 
a
_
d
r
i
v
e
_
r
e
t
r
y
_
r
e
c
u
r
s
i
o
n
_
a
n
s
w
e
r
_
r
e
s
u
m
e
s
_
w
i
t
h
_
t
h
e
_
r
e
t
r
y
_
s
p
e
n
t
(
)
 
{
 
 
 
 
u
s
e
 
s
u
p
e
r
:
:
s
u
p
e
r
:
:
t
r
a
c
k
_
f
r
e
s
h
:
:
P
r
o
c
e
s
s
M
o
v
e
m
e
n
t
A
r
g
s
;
 
 
 
 
u
s
e
 
s
u
p
e
r
:
:
s
u
p
e
r
:
:
t
r
a
c
k
_
p
r
o
c
e
s
s
:
:
T
r
a
c
k
F
a
m
i
l
y
;
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
_
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
t
a
n
k
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
T
A
N
K
"
,
 
(
1
0
,
 
1
0
)
)
;
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
a
n
k
,
 
(
1
2
,
 
1
0
)
)
;
 
 
 
 
r
o
l
l
i
n
g
(
&
m
u
t
 
s
i
m
,
 
t
a
n
k
,
 
E
A
S
T
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
l
e
t
 
p
r
o
c
e
s
s
 
=
 
|
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
,
 
a
r
g
s
|
 
{
 
 
 
 
 
 
 
 
s
i
m
.
r
u
n
_
t
r
a
c
k
_
p
r
o
c
e
s
s
_
m
o
v
e
m
e
n
t
(
 
 
 
 
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
 
 
 
 
T
r
a
c
k
F
a
m
i
l
y
:
:
D
r
i
v
e
,
 
 
 
 
 
 
 
 
 
 
 
 
a
r
g
s
,
 
 
 
 
 
 
 
 
 
 
 
 
&
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
F
r
a
m
e
E
f
f
e
c
t
s
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
P
r
o
c
e
s
s
_
M
o
v
e
m
e
n
t
 
r
u
n
s
"
)
;
 
 
 
 
}
;
 
 
 
 
l
e
t
 
r
e
t
r
y
 
=
 
P
r
o
c
e
s
s
M
o
v
e
m
e
n
t
A
r
g
s
 
{
 
 
 
 
 
 
 
 
a
l
l
o
w
_
r
e
t
r
y
:
 
f
a
l
s
e
,
 
 
 
 
 
 
 
 
f
o
r
c
e
_
s
i
n
g
l
e
:
 
f
a
l
s
e
,
 
 
 
 
}
;
 
 
 
 
p
r
o
c
e
s
s
(
&
m
u
t
 
s
i
m
,
 
r
e
t
r
y
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
,
 
 
 
 
 
 
 
 
[
(
t
a
n
k
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
R
e
t
r
y
R
e
c
u
r
s
i
o
n
)
]
 
 
 
 
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
s
p
a
w
n
_
o
b
j
e
c
t
_
a
t
_
h
e
i
g
h
t
(
"
S
T
U
C
K
"
,
 
"
R
u
s
s
i
a
n
s
"
,
 
1
1
,
 
1
0
,
 
0
,
 
0
,
 
&
r
u
l
e
s
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
s
p
a
w
n
s
"
)
;
 
 
 
 
p
r
o
c
e
s
s
(
&
m
u
t
 
s
i
m
,
 
P
r
o
c
e
s
s
M
o
v
e
m
e
n
t
A
r
g
s
:
:
O
U
T
E
R
)
;
 
 
 
 
l
e
t
 
f
o
o
t
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
t
a
n
k
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
f
o
o
t
.
n
a
v
i
g
a
t
i
o
n
.
n
a
v
_
c
o
m
(
)
,
 
N
o
n
e
,
 
"
t
h
e
 
r
e
f
u
s
e
d
 
s
t
e
p
 
s
t
o
p
s
 
i
t
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
.
i
s
_
e
m
p
t
y
(
)
,
 
 
 
 
 
 
 
 
"
n
o
 
r
e
t
r
y
 
w
a
i
t
s
"
 
 
 
 
)
;
}
/
/
/
 
T
h
e
 
r
e
q
u
e
s
t
 
t
h
a
t
 
t
a
k
e
s
 
t
h
e
 
a
n
s
w
e
r
 
t
o
 
D
r
i
v
e
'
s
 
s
e
c
o
n
d
-
s
t
a
g
e
 
c
o
d
e
-
4
/
5
/
/
/
 
r
e
-
e
n
t
r
y
,
 
P
r
o
c
e
s
s
_
M
o
v
e
m
e
n
t
(
1
,
 
1
)
 
o
n
c
e
 
i
t
 
c
l
e
a
r
e
d
 
t
h
e
 
p
a
t
h
/
/
/
 
(
0
x
4
B
4
1
B
3
.
.
0
x
4
B
4
1
F
7
)
,
 
r
e
s
u
m
e
s
 
w
i
t
h
 
a
r
g
u
m
e
n
t
 
3
 
s
e
t
,
 
s
o
 
t
h
e
 
n
e
w
 
r
o
u
t
e
'
s
/
/
/
 
f
i
r
s
t
 
t
r
a
c
k
 
r
u
n
s
 
s
t
r
a
i
g
h
t
 
(
0
x
4
B
3
F
7
D
.
.
0
x
4
B
3
F
9
3
)
 
i
n
s
t
e
a
d
 
o
f
 
t
u
r
n
i
n
g
 
i
n
t
o
 
t
h
e
/
/
/
 
s
a
m
e
 
r
e
f
u
s
a
l
.
 
A
 
H
U
T
 
l
e
a
v
e
s
 
t
h
e
 
a
r
m
e
d
 
t
a
n
k
 
o
n
e
 
t
w
o
-
s
t
e
p
 
r
o
u
t
e
,
 
e
a
s
t
 
a
n
d
/
/
/
 
t
h
e
n
 
s
o
u
t
h
-
e
a
s
t
 
i
n
t
o
 
a
n
 
e
n
e
m
y
,
 
w
h
i
c
h
 
r
e
f
u
s
e
s
 
i
t
 
w
i
t
h
 
c
o
d
e
 
5
/
/
/
 
(
0
x
0
0
7
3
F
B
7
1
.
.
0
x
0
0
7
3
F
B
9
0
 
r
e
f
u
s
e
s
 
o
n
l
y
 
a
n
 
u
n
a
r
m
e
d
 
U
n
i
t
)
.
#
[
t
e
s
t
]
f
n
 
a
_
d
r
i
v
e
_
r
e
e
n
t
r
y
_
a
n
s
w
e
r
_
r
u
n
s
_
t
h
e
_
n
e
w
_
r
o
u
t
e
_
s
t
r
a
i
g
h
t
(
)
 
{
 
 
 
 
u
s
e
 
s
u
p
e
r
:
:
s
u
p
e
r
:
:
t
r
a
c
k
_
f
r
e
s
h
:
:
P
r
o
c
e
s
s
M
o
v
e
m
e
n
t
A
r
g
s
;
 
 
 
 
u
s
e
 
s
u
p
e
r
:
:
s
u
p
e
r
:
:
t
r
a
c
k
_
p
r
o
c
e
s
s
:
:
T
r
a
c
k
F
a
m
i
l
y
;
 
 
 
 
c
o
n
s
t
 
S
O
U
T
H
_
E
A
S
T
_
S
T
E
P
:
 
u
8
 
=
 
3
;
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
_
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
H
U
T
"
,
 
(
1
1
,
 
1
1
)
)
;
 
 
 
 
s
i
m
.
s
p
a
w
n
_
o
b
j
e
c
t
_
a
t
_
h
e
i
g
h
t
(
"
S
T
U
C
K
"
,
 
"
R
u
s
s
i
a
n
s
"
,
 
1
2
,
 
1
1
,
 
0
,
 
0
,
 
&
r
u
l
e
s
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
s
p
a
w
n
s
"
)
;
 
 
 
 
l
e
t
 
t
a
n
k
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
G
U
N
T
A
N
K
"
,
 
(
1
0
,
 
1
0
)
)
;
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
a
n
k
,
 
(
1
2
,
 
1
1
)
)
;
 
 
 
 
r
o
l
l
i
n
g
(
&
m
u
t
 
s
i
m
,
 
t
a
n
k
,
 
E
A
S
T
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
l
e
t
 
p
r
o
c
e
s
s
 
=
 
|
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
s
i
m
.
r
u
n
_
t
r
a
c
k
_
p
r
o
c
e
s
s
_
m
o
v
e
m
e
n
t
(
 
 
 
 
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
 
 
 
 
T
r
a
c
k
F
a
m
i
l
y
:
:
D
r
i
v
e
,
 
 
 
 
 
 
 
 
 
 
 
 
P
r
o
c
e
s
s
M
o
v
e
m
e
n
t
A
r
g
s
:
:
O
U
T
E
R
,
 
 
 
 
 
 
 
 
 
 
 
 
&
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
F
r
a
m
e
E
f
f
e
c
t
s
:
:
d
e
f
a
u
l
t
(
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
P
r
o
c
e
s
s
_
M
o
v
e
m
e
n
t
 
r
u
n
s
"
)
;
 
 
 
 
}
;
 
 
 
 
p
r
o
c
e
s
s
(
&
m
u
t
 
s
i
m
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
p
r
o
c
e
s
s
(
&
m
u
t
 
s
i
m
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
,
 
 
 
 
 
 
 
 
[
(
t
a
n
k
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
S
t
r
a
i
g
h
t
R
e
e
n
t
r
y
 
{
 
a
l
l
o
w
_
r
e
t
r
y
:
 
t
r
u
e
 
}
)
]
,
 
 
 
 
 
 
 
 
"
t
h
e
 
s
e
c
o
n
d
 
c
e
l
l
 
r
e
f
u
s
e
d
 
t
h
e
 
t
u
r
n
 
a
n
d
 
t
h
e
 
r
e
-
e
n
t
r
y
 
w
a
i
t
s
"
 
 
 
 
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
p
r
o
c
e
s
s
(
&
m
u
t
 
s
i
m
)
;
 
 
 
 
l
e
t
 
f
o
o
t
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
t
a
n
k
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
f
o
o
t
.
n
a
v
i
g
a
t
i
o
n
.
p
a
t
h
_
r
e
p
l
a
y
(
)
.
r
e
m
a
i
n
i
n
g
_
d
i
r
e
c
t
i
o
n
s
(
)
,
 
 
 
 
 
 
 
 
[
S
O
U
T
H
_
E
A
S
T
_
S
T
E
P
]
,
 
 
 
 
 
 
 
 
"
t
h
e
 
s
t
r
a
i
g
h
t
 
t
r
a
c
k
 
t
a
k
e
s
 
o
n
e
 
w
o
r
d
"
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
!
(
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
.
i
s
_
e
m
p
t
y
(
)
)
;
}
/
/
/
 
O
v
e
r
 
t
h
e
 
c
a
p
 
a
 
p
a
s
s
 
t
a
k
e
s
 
t
h
e
 
r
e
g
i
s
t
r
a
t
i
o
n
s
 
f
r
o
m
 
t
h
e
 
n
e
x
t
 
t
u
r
n
 
o
n
,
/
/
/
 
w
r
a
p
p
i
n
g
 
r
o
u
n
d
 
t
o
 
t
h
e
 
l
o
w
e
s
t
 
i
d
s
,
 
a
n
d
 
m
o
v
e
s
 
t
h
e
 
t
u
r
n
 
t
o
 
t
h
e
 
f
i
r
s
t
 
o
n
e
 
i
t
/
/
/
 
l
e
a
v
e
s
 
o
u
t
;
 
u
n
d
e
r
 
i
t
 
a
 
p
a
s
s
 
t
a
k
e
s
 
t
h
e
m
 
a
l
l
 
a
n
d
 
k
e
e
p
s
 
t
h
e
 
t
u
r
n
.
#
[
t
e
s
t
]
f
n
 
a
_
c
a
p
p
e
d
_
p
a
s
s
_
t
a
k
e
s
_
i
t
s
_
t
u
r
n
_
r
o
u
n
d
_
t
h
e
_
i
d
s
(
)
 
{
 
 
 
 
l
e
t
 
p
e
n
d
i
n
g
 
=
 
|
i
d
s
:
 
&
[
u
6
4
]
|
 
-
>
 
V
e
c
<
(
u
6
4
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
)
>
 
{
 
 
 
 
 
 
 
 
i
d
s
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
&
i
d
|
 
(
i
d
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
i
d
s
 
=
 
|
t
u
r
n
:
 
(
V
e
c
<
(
u
6
4
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
)
>
,
 
V
e
c
<
(
u
6
4
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
)
>
)
|
 
{
 
 
 
 
 
 
 
 
l
e
t
 
i
d
s
 
=
 
|
t
u
r
n
:
 
V
e
c
<
(
u
6
4
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
)
>
|
 
-
>
 
V
e
c
<
u
6
4
>
 
{
 
 
 
 
 
 
 
 
 
 
 
 
t
u
r
n
.
i
n
t
o
_
i
t
e
r
(
)
.
m
a
p
(
|
(
i
d
,
 
_
)
|
 
i
d
)
.
c
o
l
l
e
c
t
(
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
(
i
d
s
(
t
u
r
n
.
0
)
,
 
i
d
s
(
t
u
r
n
.
1
)
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
m
u
t
 
n
e
x
t
 
=
 
5
;
 
 
 
 
l
e
t
 
t
u
r
n
 
=
 
t
a
k
e
_
t
u
r
n
(
p
e
n
d
i
n
g
(
&
[
2
,
 
4
,
 
6
]
)
,
 
&
m
u
t
 
n
e
x
t
,
 
3
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
i
d
s
(
t
u
r
n
)
,
 
(
v
e
c
!
[
6
,
 
2
,
 
4
]
,
 
v
e
c
!
[
]
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
n
e
x
t
,
 
5
,
 
"
a
 
p
a
s
s
 
u
n
d
e
r
 
t
h
e
 
c
a
p
 
k
e
e
p
s
 
t
h
e
 
t
u
r
n
"
)
;
 
 
 
 
l
e
t
 
f
i
v
e
 
=
 
[
2
,
 
4
,
 
6
,
 
8
,
 
1
0
]
;
 
 
 
 
l
e
t
 
t
u
r
n
 
=
 
t
a
k
e
_
t
u
r
n
(
p
e
n
d
i
n
g
(
&
f
i
v
e
)
,
 
&
m
u
t
 
n
e
x
t
,
 
3
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
i
d
s
(
t
u
r
n
)
,
 
(
v
e
c
!
[
6
,
 
8
,
 
1
0
]
,
 
v
e
c
!
[
2
,
 
4
]
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
n
e
x
t
,
 
2
)
;
 
 
 
 
l
e
t
 
t
u
r
n
 
=
 
t
a
k
e
_
t
u
r
n
(
p
e
n
d
i
n
g
(
&
f
i
v
e
)
,
 
&
m
u
t
 
n
e
x
t
,
 
3
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
i
d
s
(
t
u
r
n
)
,
 
(
v
e
c
!
[
2
,
 
4
,
 
6
]
,
 
v
e
c
!
[
8
,
 
1
0
]
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
n
e
x
t
,
 
8
)
;
 
 
 
 
l
e
t
 
t
u
r
n
 
=
 
t
a
k
e
_
t
u
r
n
(
p
e
n
d
i
n
g
(
&
f
i
v
e
)
,
 
&
m
u
t
 
n
e
x
t
,
 
3
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
i
d
s
(
t
u
r
n
)
,
 
(
v
e
c
!
[
8
,
 
1
0
,
 
2
]
,
 
v
e
c
!
[
4
,
 
6
]
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
n
e
x
t
,
 
4
)
;
}
/
/
/
 
A
 
p
a
s
s
 
a
n
s
w
e
r
s
 
a
t
 
m
o
s
t
 
[
`
S
E
A
R
C
H
E
S
_
P
E
R
_
P
A
S
S
`
]
 
r
e
g
i
s
t
r
a
t
i
o
n
s
.
 
A
 
F
o
o
t
 
i
t
/
/
/
 
l
e
a
v
e
s
 
o
u
t
 
h
a
s
 
n
o
 
a
n
s
w
e
r
,
 
s
o
 
i
t
s
 
r
e
q
u
e
s
t
 
r
e
g
i
s
t
e
r
s
 
a
g
a
i
n
,
 
a
n
d
 
t
h
e
 
n
e
x
t
/
/
/
 
c
a
p
p
e
d
 
p
a
s
s
 
s
t
a
r
t
s
 
w
h
e
r
e
 
t
h
i
s
 
o
n
e
 
s
t
o
p
p
e
d
.
 
T
h
e
 
t
u
r
n
 
i
s
 
s
a
v
e
d
 
a
n
d
 
h
a
s
h
e
d
.
#
[
t
e
s
t
]
f
n
 
a
_
p
a
s
s
_
a
n
s
w
e
r
s
_
a
t
_
m
o
s
t
_
i
t
s
_
c
a
p
_
a
n
d
_
t
h
e
_
r
e
s
t
_
w
a
i
t
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
_
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
l
e
t
 
c
a
p
 
=
 
S
E
A
R
C
H
E
S
_
P
E
R
_
P
A
S
S
 
a
s
 
u
6
4
;
 
 
 
 
/
/
 
I
d
s
 
n
o
 
o
b
j
e
c
t
 
h
o
l
d
s
:
 
e
a
c
h
 
s
e
a
r
c
h
 
f
i
n
d
s
 
n
o
 
r
e
q
u
e
s
t
 
t
o
 
a
n
s
w
e
r
.
 
 
 
 
l
e
t
 
(
f
i
r
s
t
,
 
e
n
d
)
 
=
 
(
1
_
0
0
0
_
0
0
0
,
 
1
_
0
0
0
_
0
0
0
 
+
 
c
a
p
 
+
 
1
0
)
;
 
 
 
 
f
o
r
 
i
d
 
i
n
 
f
i
r
s
t
.
.
e
n
d
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
}
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
a
n
s
w
e
r
e
d
,
 
(
f
i
r
s
t
.
.
f
i
r
s
t
 
+
 
c
a
p
)
.
c
o
l
l
e
c
t
:
:
<
V
e
c
<
_
>
>
(
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
n
e
x
t
_
t
u
r
n
,
 
f
i
r
s
t
 
+
 
c
a
p
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
e
n
d
 
-
 
1
,
 
 
 
 
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
"
a
 
F
o
o
t
 
t
h
e
 
p
a
s
s
 
l
e
f
t
 
o
u
t
 
r
e
g
i
s
t
e
r
s
 
a
g
a
i
n
"
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
!
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
f
i
r
s
t
,
 
 
 
 
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
"
a
 
F
o
o
t
 
t
h
e
 
p
a
s
s
 
a
n
s
w
e
r
e
d
 
c
l
a
i
m
s
 
i
t
s
 
s
l
o
t
"
 
 
 
 
)
;
 
 
 
 
l
e
t
 
b
y
t
e
s
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
s
a
v
e
(
&
s
i
m
,
 
0
,
 
0
,
 
"
p
a
t
h
_
b
a
t
c
h
_
t
u
r
n
"
,
 
0
)
;
 
 
 
 
l
e
t
 
r
e
s
t
o
r
e
d
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
l
o
a
d
(
&
b
y
t
e
s
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
t
h
e
 
s
a
v
e
 
l
o
a
d
s
"
)
 
 
 
 
 
 
 
 
.
s
i
m
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
r
e
s
t
o
r
e
d
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
n
e
x
t
_
t
u
r
n
,
 
f
i
r
s
t
 
+
 
c
a
p
)
;
 
 
 
 
l
e
t
 
h
a
s
h
 
=
 
s
i
m
.
s
t
a
t
e
_
h
a
s
h
(
)
;
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
.
n
e
x
t
_
t
u
r
n
 
=
 
0
;
 
 
 
 
a
s
s
e
r
t
_
n
e
!
(
s
i
m
.
s
t
a
t
e
_
h
a
s
h
(
)
,
 
h
a
s
h
,
 
"
t
h
e
 
t
u
r
n
 
i
s
 
h
a
s
h
e
d
"
)
;
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
m
u
t
(
)
.
u
n
w
r
a
p
(
)
.
n
e
x
t
_
t
u
r
n
 
=
 
f
i
r
s
t
 
+
 
c
a
p
;
 
 
 
 
s
i
m
.
f
i
n
i
s
h
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
f
o
r
 
i
d
 
i
n
 
f
i
r
s
t
.
.
e
n
d
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
}
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
l
e
t
 
m
u
t
 
s
e
c
o
n
d
:
 
V
e
c
<
u
6
4
>
 
=
 
(
f
i
r
s
t
 
+
 
c
a
p
.
.
e
n
d
)
.
c
h
a
i
n
(
f
i
r
s
t
.
.
f
i
r
s
t
 
+
 
c
a
p
 
-
 
1
0
)
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
s
e
c
o
n
d
.
s
o
r
t
_
u
n
s
t
a
b
l
e
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
a
n
s
w
e
r
e
d
,
 
s
e
c
o
n
d
,
 
"
t
h
e
 
n
e
x
t
 
p
a
s
s
 
w
r
a
p
s
 
r
o
u
n
d
"
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
n
e
x
t
_
t
u
r
n
,
 
f
i
r
s
t
 
+
 
c
a
p
 
-
 
1
0
)
;
}
/
/
/
 
A
n
 
u
r
g
e
n
c
y
-
2
 
c
o
d
e
-
2
 
r
e
-
p
a
t
h
,
 
a
s
 
a
 
F
o
o
t
 
p
a
s
t
 
i
t
s
 
b
l
o
c
k
a
g
e
 
t
i
m
e
r
 
a
s
k
s
 
i
t
.
c
o
n
s
t
 
U
R
G
E
N
T
:
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
 
=
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
C
o
d
e
2
L
a
d
d
e
r
 
{
 
u
r
g
e
n
c
y
:
 
2
 
}
;
/
/
/
 
E
i
g
h
t
 
i
n
f
a
n
t
r
y
m
e
n
 
w
i
t
h
 
r
o
u
t
e
s
 
a
c
r
o
s
s
 
t
h
e
 
a
r
e
n
a
,
 
e
a
c
h
 
a
n
s
w
e
r
e
d
 
a
l
o
n
e
.
f
n
 
e
i
g
h
t
_
l
a
d
d
e
r
s
(
r
u
l
e
s
:
 
&
R
u
l
e
S
e
t
)
 
-
>
 
(
S
i
m
u
l
a
t
i
o
n
,
 
V
e
c
<
u
6
4
>
)
 
{
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
_
)
 
=
 
a
r
e
n
a
(
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
l
a
d
d
e
r
s
 
=
 
(
0
.
.
8
u
1
6
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
i
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
n
f
a
n
t
r
y
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
r
u
l
e
s
,
 
"
E
1
"
,
 
(
1
,
 
3
 
+
 
3
 
*
 
i
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
r
u
l
e
s
,
 
i
n
f
a
n
t
r
y
,
 
(
3
0
,
 
2
4
 
-
 
3
 
*
 
i
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
n
f
a
n
t
r
y
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
(
s
i
m
,
 
l
a
d
d
e
r
s
)
}
/
/
/
 
R
e
g
i
s
t
e
r
s
 
`
r
e
q
u
e
s
t
`
 
f
o
r
 
e
a
c
h
 
o
f
 
`
i
d
s
`
.
f
n
 
r
e
g
i
s
t
e
r
_
a
s
(
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
,
 
i
d
s
:
 
&
[
u
6
4
]
,
 
r
e
q
u
e
s
t
:
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
)
 
{
 
 
 
 
f
o
r
 
&
i
d
 
i
n
 
i
d
s
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
q
u
e
s
t
 
 
 
 
 
 
 
 
)
)
;
 
 
 
 
}
}
/
/
/
 
R
e
g
i
s
t
e
r
s
 
a
n
 
u
r
g
e
n
c
y
-
2
 
r
e
-
p
a
t
h
 
f
o
r
 
e
a
c
h
 
o
f
 
`
i
d
s
`
.
f
n
 
r
e
g
i
s
t
e
r
(
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
,
 
i
d
s
:
 
&
[
u
6
4
]
)
 
{
 
 
 
 
r
e
g
i
s
t
e
r
_
a
s
(
s
i
m
,
 
i
d
s
,
 
U
R
G
E
N
T
)
;
}
/
/
/
 
A
 
p
a
s
s
 
a
n
s
w
e
r
s
 
i
t
s
 
c
o
d
e
-
2
 
r
e
-
p
a
t
h
s
 
a
t
 
e
a
c
h
 
u
r
g
e
n
c
y
 
i
n
 
t
h
e
i
r
 
t
u
r
n
'
s
 
o
r
d
e
r
/
/
/
 
w
h
i
l
e
 
t
h
e
 
o
n
e
s
 
b
e
f
o
r
e
 
s
t
a
y
 
u
n
d
e
r
 
t
h
e
 
t
u
r
n
'
s
 
b
u
d
g
e
t
 
o
f
 
e
x
p
a
n
s
i
o
n
s
;
 
t
h
e
/
/
/
 
r
e
s
t
 
r
e
g
i
s
t
e
r
 
a
g
a
i
n
 
a
t
 
t
h
e
i
r
 
u
r
g
e
n
c
y
,
 
a
n
d
 
t
h
e
 
n
e
x
t
 
p
a
s
s
 
s
t
a
r
t
s
 
t
h
e
 
t
u
r
n
/
/
/
 
a
t
 
t
h
e
 
f
i
r
s
t
 
o
f
 
t
h
e
m
.
 
W
h
i
c
h
 
o
n
e
s
 
i
t
 
a
n
s
w
e
r
s
 
d
o
e
s
 
n
o
t
 
d
e
p
e
n
d
 
o
n
 
t
h
e
/
/
/
 
t
h
r
e
a
d
s
 
(
o
n
e
 
w
o
r
k
e
r
 
t
a
k
e
s
 
t
h
e
 
r
e
-
p
a
t
h
s
 
p
a
s
t
 
t
h
e
 
b
u
d
g
e
t
 
o
n
l
y
 
a
f
t
e
r
 
i
t
 
i
s
/
/
/
 
s
p
e
n
t
,
 
a
n
d
 
s
k
i
p
s
 
t
h
e
m
)
.
#
[
t
e
s
t
]
f
n
 
a
_
p
a
s
s
_
a
n
s
w
e
r
s
_
e
a
c
h
_
u
r
g
e
n
c
y
s
_
r
e
p
a
t
h
s
_
w
i
t
h
i
n
_
i
t
s
_
b
u
d
g
e
t
(
)
 
{
 
 
 
 
f
o
r
 
(
r
e
p
a
t
h
,
 
o
t
h
e
r
)
 
i
n
 
[
(
U
R
G
E
N
T
,
 
C
O
D
E
2
)
,
 
(
C
O
D
E
2
,
 
U
R
G
E
N
T
)
]
 
{
 
 
 
 
 
 
 
 
a
n
s
w
e
r
s
_
r
e
p
a
t
h
s
_
w
i
t
h
i
n
_
t
h
e
_
b
u
d
g
e
t
(
r
e
p
a
t
h
,
 
o
t
h
e
r
)
;
 
 
 
 
}
}
/
/
/
 
[
`
a
_
p
a
s
s
_
a
n
s
w
e
r
s
_
e
a
c
h
_
u
r
g
e
n
c
y
s
_
r
e
p
a
t
h
s
_
w
i
t
h
i
n
_
i
t
s
_
b
u
d
g
e
t
`
]
 
f
o
r
 
c
o
d
e
-
2
/
/
/
 
r
e
-
p
a
t
h
s
 
`
r
e
p
a
t
h
`
,
 
w
h
o
s
e
 
F
o
o
t
s
 
a
s
k
 
`
o
t
h
e
r
`
 
w
h
e
n
 
t
h
e
y
 
r
e
g
i
s
t
e
r
 
a
g
a
i
n
.
f
n
 
a
n
s
w
e
r
s
_
r
e
p
a
t
h
s
_
w
i
t
h
i
n
_
t
h
e
_
b
u
d
g
e
t
(
r
e
p
a
t
h
:
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
,
 
o
t
h
e
r
:
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
)
 
{
 
 
 
 
l
e
t
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
C
o
d
e
2
L
a
d
d
e
r
 
{
 
u
r
g
e
n
c
y
 
}
 
=
 
r
e
p
a
t
h
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
u
n
r
e
a
c
h
a
b
l
e
!
(
"
a
 
c
o
d
e
-
2
 
r
e
-
p
a
t
h
"
)
;
 
 
 
 
}
;
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
r
u
n
 
=
 
|
t
h
r
e
a
d
s
:
 
u
s
i
z
e
|
 
{
 
 
 
 
 
 
 
 
l
e
t
 
p
o
o
l
 
=
 
r
a
y
o
n
:
:
T
h
r
e
a
d
P
o
o
l
B
u
i
l
d
e
r
:
:
n
e
w
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
n
u
m
_
t
h
r
e
a
d
s
(
t
h
r
e
a
d
s
)
 
 
 
 
 
 
 
 
 
 
 
 
.
b
u
i
l
d
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
a
 
w
o
r
k
e
r
 
p
o
o
l
"
)
;
 
 
 
 
 
 
 
 
p
o
o
l
.
i
n
s
t
a
l
l
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
l
a
d
d
e
r
s
)
 
=
 
e
i
g
h
t
_
l
a
d
d
e
r
s
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
W
i
t
h
o
u
t
 
a
 
b
u
d
g
e
t
 
e
v
e
r
y
 
r
e
-
p
a
t
h
 
i
s
 
a
n
s
w
e
r
e
d
;
 
a
l
o
n
e
,
 
e
a
c
h
 
m
a
k
e
s
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
t
h
e
 
e
x
p
a
n
s
i
o
n
s
 
i
t
 
m
a
k
e
s
 
i
n
 
t
h
e
 
b
a
t
c
h
.
 
 
 
 
 
 
 
 
 
 
 
 
r
e
g
i
s
t
e
r
_
a
s
(
&
m
u
t
 
s
i
m
,
 
&
l
a
d
d
e
r
s
,
 
r
e
p
a
t
h
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
p
a
t
h
_
s
e
a
r
c
h
e
s
_
w
i
t
h
i
n
(
&
r
u
l
e
s
,
 
u
6
4
:
:
M
A
X
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
a
n
s
w
e
r
e
d
,
 
l
a
d
d
e
r
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
s
i
m
.
p
a
t
h
_
g
r
i
d
_
s
n
a
p
s
h
o
t
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
u
n
t
s
 
=
 
s
i
m
.
m
o
v
e
m
e
n
t
_
p
a
s
s
_
c
a
c
h
e
.
c
u
r
r
e
n
t
_
b
l
o
c
k
e
r
_
p
l
a
n
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
u
m
m
y
 
=
 
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
s
h
a
r
e
d
_
c
e
l
l
_
d
u
m
m
y
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
l
o
n
e
:
 
V
e
c
<
(
O
p
t
i
o
n
<
B
a
t
c
h
e
d
S
e
a
r
c
h
>
,
 
u
6
4
)
>
 
=
 
l
a
d
d
e
r
s
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
&
i
d
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
e
f
o
r
e
 
=
 
s
e
a
r
c
h
_
s
t
e
p
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
n
s
w
e
r
 
=
 
d
u
m
m
y
.
d
e
t
a
c
h
e
d
(
|
|
 
{
                        let request = sim
                            .batched_request(id, repath)
                            .expect("the mover has a request");
                        sim.batched_search(id, &request, &rules, &grid, counts, None, None, None)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
a
n
s
w
e
r
,
 
s
e
a
r
c
h
_
s
t
e
p
s
(
)
 
-
 
b
e
f
o
r
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
l
o
n
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
l
l
(
|
(
a
n
s
w
e
r
,
 
s
t
e
p
s
)
|
 
a
n
s
w
e
r
.
i
s
_
s
o
m
e
(
)
 
&
&
 
*
s
t
e
p
s
 
>
 
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
e
v
e
r
y
 
r
e
-
p
a
t
h
 
s
e
a
r
c
h
e
s
"
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
f
i
r
s
t
 
t
w
o
 
s
t
a
y
 
u
n
d
e
r
 
t
h
e
 
b
u
d
g
e
t
 
a
n
d
 
t
h
e
 
t
h
i
r
d
 
r
e
a
c
h
e
s
 
i
t
.
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
f
i
n
i
s
h
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
g
i
s
t
e
r
_
a
s
(
&
m
u
t
 
s
i
m
,
 
&
l
a
d
d
e
r
s
,
 
r
e
p
a
t
h
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
u
d
g
e
t
 
=
 
a
l
o
n
e
[
0
]
.
1
 
+
 
a
l
o
n
e
[
1
]
.
1
 
+
 
1
;
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
p
a
t
h
_
s
e
a
r
c
h
e
s
_
w
i
t
h
i
n
(
&
r
u
l
e
s
,
 
b
u
d
g
e
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
a
n
s
w
e
r
e
d
,
 
l
a
d
d
e
r
s
[
.
.
3
]
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
i
d
,
 
(
a
n
s
w
e
r
,
 
_
)
)
 
i
n
 
l
a
d
d
e
r
s
.
i
t
e
r
(
)
.
z
i
p
(
&
a
l
o
n
e
)
.
t
a
k
e
(
3
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
r
e
a
d
y
[
i
d
]
.
a
n
s
w
e
r
,
 
*
a
n
s
w
e
r
,
 
"
{
i
d
}
'
s
 
a
n
s
w
e
r
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
&
i
d
 
i
n
 
&
l
a
d
d
e
r
s
[
3
.
.
]
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
t
h
e
r
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
{
i
d
}
 
r
e
g
i
s
t
e
r
s
 
a
g
a
i
n
"
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
p
e
n
d
i
n
g
 
=
 
&
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
p
e
n
d
i
n
g
.
l
a
s
t
(
)
,
 
S
o
m
e
(
&
(
i
d
,
 
r
e
p
a
t
h
)
)
,
 
"
{
i
d
}
 
k
e
e
p
s
 
{
u
r
g
e
n
c
y
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
T
h
e
 
n
e
x
t
 
p
a
s
s
 
s
t
a
r
t
s
 
t
h
e
 
t
u
r
n
 
a
t
 
t
h
e
 
f
i
r
s
t
 
o
n
e
 
l
e
f
t
 
o
u
t
,
 
a
h
e
a
d
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
o
f
 
a
 
l
o
w
e
r
 
i
d
 
t
h
a
t
 
r
e
g
i
s
t
e
r
s
 
a
n
e
w
,
 
a
n
d
 
a
n
s
w
e
r
s
 
i
t
 
w
h
a
t
e
v
e
r
 
i
t
s
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
b
u
d
g
e
t
.
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
f
i
n
i
s
h
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
g
i
s
t
e
r
_
a
s
(
&
m
u
t
 
s
i
m
,
 
&
l
a
d
d
e
r
s
[
.
.
1
]
,
 
r
e
p
a
t
h
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
p
a
t
h
_
s
e
a
r
c
h
e
s
_
w
i
t
h
i
n
(
&
r
u
l
e
s
,
 
1
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
a
n
s
w
e
r
e
d
,
 
[
l
a
d
d
e
r
s
[
3
]
]
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
w
a
i
t
i
n
g
:
 
V
e
c
<
_
>
 
=
 
b
a
t
c
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
l
e
f
t
_
o
u
t
_
c
o
d
e
2
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
(
&
i
d
,
 
&
u
)
|
 
(
i
d
,
 
u
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
x
p
e
c
t
e
d
:
 
V
e
c
<
_
>
 
=
 
l
a
d
d
e
r
s
[
4
.
.
]
.
i
t
e
r
(
)
.
m
a
p
(
|
&
i
d
|
 
(
i
d
,
 
u
r
g
e
n
c
y
)
)
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
e
x
p
e
c
t
e
d
.
i
n
s
e
r
t
(
0
,
 
(
l
a
d
d
e
r
s
[
0
]
,
 
u
r
g
e
n
c
y
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
w
a
i
t
i
n
g
,
 
e
x
p
e
c
t
e
d
)
;
 
 
 
 
 
 
 
 
 
 
 
 
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
a
d
d
e
r
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
l
o
n
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
n
t
o
_
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
(
_
,
 
s
t
e
p
s
)
|
 
s
t
e
p
s
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
:
:
<
V
e
c
<
_
>
>
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
r
u
n
(
1
)
,
 
r
u
n
(
4
)
,
 
"
u
r
g
e
n
c
y
 
{
u
r
g
e
n
c
y
}
"
)
;
}
/
/
/
 
W
i
t
h
 
a
 
b
u
d
g
e
t
 
o
f
 
o
n
e
 
e
x
p
a
n
s
i
o
n
 
a
 
p
a
s
s
 
a
n
s
w
e
r
s
 
o
n
l
y
 
t
h
e
 
f
i
r
s
t
 
u
r
g
e
n
c
y
-
2
/
/
/
 
r
e
-
p
a
t
h
,
 
o
n
 
a
n
y
 
n
u
m
b
e
r
 
o
f
 
t
h
r
e
a
d
s
,
 
a
n
d
 
t
h
e
 
o
n
e
s
 
a
f
t
e
r
 
i
t
 
s
t
o
p
 
o
r
 
d
o
 
n
o
t
/
/
/
 
s
t
a
r
t
.
 
T
h
r
e
e
 
i
n
f
a
n
t
r
y
m
e
n
 
w
a
l
k
 
a
 
s
e
r
p
e
n
t
i
n
e
 
o
f
 
o
n
e
-
c
e
l
l
 
l
a
n
e
s
,
 
o
v
e
r
 
t
w
o
/
/
/
 
s
t
r
i
d
e
s
 
o
f
 
e
x
p
a
n
s
i
o
n
s
 
e
a
c
h
.
 
O
n
 
o
n
e
 
w
o
r
k
e
r
 
t
h
e
 
s
e
c
o
n
d
 
a
n
d
 
t
h
i
r
d
 
d
o
 
n
o
t
/
/
/
 
s
t
a
r
t
.
 
O
n
 
t
w
o
 
t
h
e
 
s
e
c
o
n
d
 
m
a
y
 
r
u
n
 
b
e
s
i
d
e
 
t
h
e
 
f
i
r
s
t
 
a
n
d
 
s
t
o
p
 
a
t
 
a
n
 
a
s
k
;
/
/
/
 
t
h
e
 
t
h
i
r
d
 
i
s
 
t
a
k
e
n
 
o
n
l
y
 
o
n
c
e
 
o
n
e
 
o
f
 
t
h
e
m
 
i
s
 
d
o
n
e
,
 
s
o
 
i
t
 
s
t
o
p
s
 
a
t
 
i
t
s
/
/
/
 
f
i
r
s
t
 
a
s
k
 
i
f
 
i
t
 
s
t
a
r
t
s
 
a
t
 
a
l
l
.
#
[
t
e
s
t
]
f
n
 
a
_
r
e
p
a
t
h
_
p
a
s
t
_
t
h
e
_
b
u
d
g
e
t
_
s
t
o
p
s
_
o
r
_
d
o
e
s
_
n
o
t
_
s
t
a
r
t
(
)
 
{
 
 
 
 
c
o
n
s
t
 
S
I
Z
E
:
 
u
1
6
 
=
 
6
5
;
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
r
u
n
 
=
 
|
t
h
r
e
a
d
s
:
 
u
s
i
z
e
|
 
{
 
 
 
 
 
 
 
 
l
e
t
 
p
o
o
l
 
=
 
r
a
y
o
n
:
:
T
h
r
e
a
d
P
o
o
l
B
u
i
l
d
e
r
:
:
n
e
w
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
n
u
m
_
t
h
r
e
a
d
s
(
t
h
r
e
a
d
s
)
 
 
 
 
 
 
 
 
 
 
 
 
.
b
u
i
l
d
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
a
 
w
o
r
k
e
r
 
p
o
o
l
"
)
;
 
 
 
 
 
 
 
 
p
o
o
l
.
i
n
s
t
a
l
l
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
s
i
m
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
a
r
e
n
a
_
f
i
x
t
u
r
e
:
:
r
i
v
a
l
_
a
r
e
n
a
_
w
i
t
h
_
s
i
z
e
(
&
r
u
l
e
s
,
 
0
x
4
D
3
9
2
0
,
 
S
I
Z
E
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
W
a
t
e
r
 
r
o
w
s
 
b
e
t
w
e
e
n
 
t
h
e
 
l
a
n
e
s
,
 
o
p
e
n
 
a
t
 
a
l
t
e
r
n
a
t
e
 
e
n
d
s
.
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
w
a
t
e
r
 
=
 
(
1
.
.
S
I
Z
E
)
.
s
t
e
p
_
b
y
(
2
)
.
f
l
a
t
_
m
a
p
(
|
y
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
g
a
p
 
=
 
i
f
 
y
 
%
 
4
 
=
=
 
1
 
{
 
S
I
Z
E
 
-
 
1
 
}
 
e
l
s
e
 
{
 
0
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
0
.
.
S
I
Z
E
)
.
f
i
l
t
e
r
(
m
o
v
e
 
|
&
x
|
 
x
 
!
=
 
g
a
p
)
.
m
a
p
(
m
o
v
e
 
|
x
|
 
(
x
,
 
y
)
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
a
r
e
n
a
_
f
i
x
t
u
r
e
:
:
f
l
o
o
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
S
I
Z
E
,
 
w
a
t
e
r
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
 
=
 
S
o
m
e
(
O
v
e
r
l
a
y
G
r
i
d
:
:
n
e
w
(
S
I
Z
E
,
 
S
I
Z
E
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
f
o
o
t
s
:
 
V
e
c
<
u
6
4
>
 
=
 
(
0
.
.
3
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
_
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
i
d
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
E
1
"
,
 
(
0
,
 
0
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
i
d
,
 
(
S
I
Z
E
 
-
 
1
,
 
S
I
Z
E
 
-
 
1
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
A
 
p
a
s
s
 
w
i
t
h
o
u
t
 
a
 
b
u
d
g
e
t
 
b
u
i
l
d
s
 
t
h
e
 
b
l
o
c
k
e
r
 
p
l
a
n
e
 
t
h
e
 
s
e
a
r
c
h
e
s
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
a
l
o
n
e
 
r
e
a
d
.
 
 
 
 
 
 
 
 
 
 
 
 
r
e
g
i
s
t
e
r
(
&
m
u
t
 
s
i
m
,
 
&
f
o
o
t
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
p
a
t
h
_
s
e
a
r
c
h
e
s
_
w
i
t
h
i
n
(
&
r
u
l
e
s
,
 
u
6
4
:
:
M
A
X
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
s
i
m
.
p
a
t
h
_
g
r
i
d
_
s
n
a
p
s
h
o
t
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
o
u
n
t
s
 
=
 
s
i
m
.
m
o
v
e
m
e
n
t
_
p
a
s
s
_
c
a
c
h
e
.
c
u
r
r
e
n
t
_
b
l
o
c
k
e
r
_
p
l
a
n
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
u
m
m
y
 
=
 
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
s
h
a
r
e
d
_
c
e
l
l
_
d
u
m
m
y
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
s
e
a
r
c
h
 
=
 
|
i
d
,
 
k
e
e
p
_
s
e
a
r
c
h
i
n
g
:
 
O
p
t
i
o
n
<
&
d
y
n
 
F
n
(
u
3
2
)
 
-
>
 
b
o
o
l
>
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
e
f
o
r
e
 
=
 
s
e
a
r
c
h
_
s
t
e
p
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
n
s
w
e
r
 
=
 
d
u
m
m
y
.
d
e
t
a
c
h
e
d
(
|
|
 
{
                    let request = sim
                        .batched_request(id, URGENT)
                        .expect("the mover has a request");
                    sim.batched_search(
                        id,
                        &request,
                        &rules,
                        &grid,
                        counts,
                        None,
                        keep_searching,
                        None,
                    )
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
(
a
n
s
w
e
r
,
 
s
e
a
r
c
h
_
s
t
e
p
s
(
)
 
-
 
b
e
f
o
r
e
)
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
l
o
n
e
:
 
V
e
c
<
(
O
p
t
i
o
n
<
B
a
t
c
h
e
d
S
e
a
r
c
h
>
,
 
u
6
4
)
>
 
=
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
f
o
o
t
s
.
i
t
e
r
(
)
.
m
a
p
(
|
&
i
d
|
 
s
e
a
r
c
h
(
i
d
,
 
N
o
n
e
)
)
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
f
o
r
 
(
a
n
s
w
e
r
,
 
s
t
e
p
s
)
 
i
n
 
&
a
l
o
n
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
a
n
s
w
e
r
.
a
s
_
r
e
f
(
)
.
i
s
_
s
o
m
e
_
a
n
d
(
|
a
n
s
w
e
r
|
 
a
n
s
w
e
r
.
f
o
u
n
d
.
i
s
_
o
k
(
)
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
*
s
t
e
p
s
 
>
=
 
2
0
4
8
,
 
"
{
s
t
e
p
s
}
 
e
x
p
a
n
s
i
o
n
s
 
a
s
k
 
t
w
i
c
e
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
/
/
 
S
t
o
p
p
e
d
 
a
t
 
i
t
s
 
f
i
r
s
t
 
a
s
k
,
 
a
 
s
e
a
r
c
h
 
e
n
d
s
 
t
h
e
r
e
 
w
i
t
h
 
n
o
 
a
n
s
w
e
r
.
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
e
a
r
c
h
(
f
o
o
t
s
[
0
]
,
 
S
o
m
e
(
&
|
_
:
 
u
3
2
|
 
f
a
l
s
e
)
)
,
 
(
N
o
n
e
,
 
1
0
2
4
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
f
i
n
i
s
h
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
g
i
s
t
e
r
(
&
m
u
t
 
s
i
m
,
 
&
f
o
o
t
s
)
;
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
p
a
t
h
_
s
e
a
r
c
h
e
s
_
w
i
t
h
i
n
(
&
r
u
l
e
s
,
 
1
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
a
n
s
w
e
r
e
d
,
 
f
o
o
t
s
[
.
.
1
]
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
r
e
a
d
y
[
&
f
o
o
t
s
[
0
]
]
.
a
n
s
w
e
r
,
 
a
l
o
n
e
[
0
]
.
0
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
w
a
i
t
i
n
g
:
 
V
e
c
<
_
>
 
=
 
b
a
t
c
h
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
l
e
f
t
_
o
u
t
_
c
o
d
e
2
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
(
&
i
d
,
 
&
u
r
g
e
n
c
y
)
|
 
(
i
d
,
 
u
r
g
e
n
c
y
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
w
a
i
t
i
n
g
,
 
[
(
f
o
o
t
s
[
1
]
,
 
2
)
,
 
(
f
o
o
t
s
[
2
]
,
 
2
)
]
)
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
a
d
e
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
_
s
t
a
t
s
(
)
.
u
n
w
r
a
p
(
)
.
u
r
g
e
n
c
y
2
_
s
t
e
p
s
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
a
l
o
n
e
:
 
V
e
c
<
u
6
4
>
 
=
 
a
l
o
n
e
.
i
n
t
o
_
i
t
e
r
(
)
.
m
a
p
(
|
(
_
,
 
s
t
e
p
s
)
|
 
s
t
e
p
s
)
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
(
m
a
d
e
,
 
a
l
o
n
e
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
(
m
a
d
e
,
 
a
l
o
n
e
)
 
=
 
r
u
n
(
1
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
m
a
d
e
,
 
a
l
o
n
e
[
0
]
,
 
"
o
n
l
y
 
t
h
e
 
f
i
r
s
t
 
s
t
a
r
t
s
"
)
;
 
 
 
 
l
e
t
 
(
m
a
d
e
,
 
a
l
o
n
e
)
 
=
 
r
u
n
(
2
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
m
a
d
e
 
<
 
a
l
o
n
e
.
i
t
e
r
(
)
.
s
u
m
:
:
<
u
6
4
>
(
)
,
 
 
 
 
 
 
 
 
"
t
h
e
 
t
h
i
r
d
 
d
o
e
s
 
n
o
t
 
s
e
a
r
c
h
 
t
o
 
i
t
s
 
e
n
d
"
 
 
 
 
)
;
}
/
/
/
 
C
o
d
e
-
2
 
r
e
-
p
a
t
h
s
 
t
a
k
e
 
a
 
t
u
r
n
 
o
f
 
t
h
e
i
r
 
o
w
n
 
a
t
 
e
a
c
h
 
u
r
g
e
n
c
y
:
 
w
h
e
n
 
i
t
s
 
b
u
d
g
e
t
/
/
/
 
a
n
d
 
t
h
e
 
c
a
p
 
b
o
t
h
 
b
i
n
d
,
 
t
h
e
 
c
a
p
'
s
 
t
u
r
n
 
s
t
i
l
l
 
m
o
v
e
s
 
p
a
s
t
 
t
h
e
 
r
e
g
i
s
t
r
a
t
i
o
n
s
/
/
/
 
i
t
 
t
o
o
k
,
 
a
n
d
 
t
h
e
 
c
a
p
 
t
a
k
e
s
 
n
o
n
e
 
o
f
 
t
h
e
 
r
e
-
p
a
t
h
s
.
#
[
t
e
s
t
]
f
n
 
e
a
c
h
_
u
r
g
e
n
c
y
s
_
r
e
p
a
t
h
s
_
l
e
a
v
e
_
t
h
e
_
c
a
p
s
_
t
u
r
n
_
a
l
o
n
e
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
f
o
r
 
r
e
p
a
t
h
 
i
n
 
[
U
R
G
E
N
T
,
 
C
O
D
E
2
]
 
{
 
 
 
 
 
 
 
 
l
e
t
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
C
o
d
e
2
L
a
d
d
e
r
 
{
 
u
r
g
e
n
c
y
 
}
 
=
 
r
e
p
a
t
h
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
u
n
r
e
a
c
h
a
b
l
e
!
(
"
a
 
c
o
d
e
-
2
 
r
e
-
p
a
t
h
"
)
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
l
a
d
d
e
r
s
)
 
=
 
e
i
g
h
t
_
l
a
d
d
e
r
s
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
l
e
t
 
c
a
p
 
=
 
S
E
A
R
C
H
E
S
_
P
E
R
_
P
A
S
S
 
a
s
 
u
6
4
;
 
 
 
 
 
 
 
 
/
/
 
I
d
s
 
n
o
 
o
b
j
e
c
t
 
h
o
l
d
s
:
 
e
a
c
h
 
s
e
a
r
c
h
 
f
i
n
d
s
 
n
o
 
r
e
q
u
e
s
t
 
t
o
 
a
n
s
w
e
r
.
 
 
 
 
 
 
 
 
l
e
t
 
(
f
i
r
s
t
,
 
e
n
d
)
 
=
 
(
1
_
0
0
0
_
0
0
0
,
 
1
_
0
0
0
_
0
0
0
 
+
 
c
a
p
 
+
 
1
0
)
;
 
 
 
 
 
 
 
 
l
e
t
 
i
d
s
:
 
V
e
c
<
u
6
4
>
 
=
 
(
f
i
r
s
t
.
.
e
n
d
)
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
r
e
g
i
s
t
e
r
_
a
s
(
&
m
u
t
 
s
i
m
,
 
&
i
d
s
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
;
 
 
 
 
 
 
 
 
r
e
g
i
s
t
e
r
_
a
s
(
&
m
u
t
 
s
i
m
,
 
&
l
a
d
d
e
r
s
,
 
r
e
p
a
t
h
)
;
 
 
 
 
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
p
a
t
h
_
s
e
a
r
c
h
e
s
_
w
i
t
h
i
n
(
&
r
u
l
e
s
,
 
1
)
;
 
 
 
 
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
n
e
x
t
_
t
u
r
n
,
 
f
i
r
s
t
 
+
 
c
a
p
,
 
"
u
r
g
e
n
c
y
 
{
u
r
g
e
n
c
y
}
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
n
s
w
e
r
e
d
:
 
V
e
c
<
u
6
4
>
 
=
 
s
t
d
:
:
i
t
e
r
:
:
o
n
c
e
(
l
a
d
d
e
r
s
[
0
]
)
 
 
 
 
 
 
 
 
 
 
 
 
.
c
h
a
i
n
(
f
i
r
s
t
.
.
f
i
r
s
t
 
+
 
c
a
p
)
 
 
 
 
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
b
a
t
c
h
.
a
n
s
w
e
r
e
d
,
 
a
n
s
w
e
r
e
d
,
 
"
u
r
g
e
n
c
y
 
{
u
r
g
e
n
c
y
}
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
w
a
i
t
i
n
g
:
 
V
e
c
<
_
>
 
=
 
l
a
d
d
e
r
s
[
1
.
.
]
.
i
t
e
r
(
)
.
m
a
p
(
|
&
i
d
|
 
(
i
d
,
 
u
r
g
e
n
c
y
)
)
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
b
a
t
c
h
.
l
e
f
t
_
o
u
t
_
c
o
d
e
2
.
c
l
o
n
e
(
)
.
i
n
t
o
_
i
t
e
r
(
)
.
c
o
l
l
e
c
t
:
:
<
V
e
c
<
_
>
>
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
w
a
i
t
i
n
g
 
 
 
 
 
 
 
 
)
;
 
 
 
 
}
}
/
/
/
 
F
o
u
r
 
F
o
o
t
s
 
a
t
 
e
a
c
h
 
u
r
g
e
n
c
y
 
t
h
a
t
 
a
s
k
 
a
 
r
e
-
p
a
t
h
 
a
t
 
e
v
e
r
y
 
p
a
s
s
,
 
w
i
t
h
 
b
u
d
g
e
t
s
/
/
/
 
t
h
a
t
 
a
n
s
w
e
r
 
o
n
e
 
a
 
p
a
s
s
,
 
a
r
e
 
e
a
c
h
 
a
n
s
w
e
r
e
d
 
o
n
c
e
 
i
n
 
f
o
u
r
 
p
a
s
s
e
s
,
 
o
n
e
 
a
t
/
/
/
 
e
a
c
h
 
u
r
g
e
n
c
y
 
a
 
p
a
s
s
:
 
e
a
c
h
 
u
r
g
e
n
c
y
'
s
 
t
u
r
n
 
h
a
s
 
i
t
s
 
o
w
n
 
b
u
d
g
e
t
 
a
n
d
 
r
e
s
u
m
e
s
/
/
/
 
a
t
 
t
h
e
 
f
i
r
s
t
 
r
e
-
p
a
t
h
 
i
t
s
 
b
u
d
g
e
t
 
c
u
t
,
 
n
o
t
 
a
t
 
a
 
l
o
w
e
r
 
i
d
 
c
u
t
 
a
f
t
e
r
 
i
t
.
#
[
t
e
s
t
]
f
n
 
r
e
p
a
t
h
s
_
a
s
k
e
d
_
e
v
e
r
y
_
p
a
s
s
_
t
a
k
e
_
t
h
e
_
b
u
d
g
e
t
_
i
n
_
t
u
r
n
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
l
a
d
d
e
r
s
)
 
=
 
e
i
g
h
t
_
l
a
d
d
e
r
s
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
(
u
r
g
e
n
t
,
 
s
i
d
e
)
 
=
 
l
a
d
d
e
r
s
.
s
p
l
i
t
_
a
t
(
4
)
;
 
 
 
 
f
o
r
 
p
a
s
s
 
i
n
 
0
.
.
4
 
{
 
 
 
 
 
 
 
 
r
e
g
i
s
t
e
r
_
a
s
(
&
m
u
t
 
s
i
m
,
 
u
r
g
e
n
t
,
 
U
R
G
E
N
T
)
;
 
 
 
 
 
 
 
 
r
e
g
i
s
t
e
r
_
a
s
(
&
m
u
t
 
s
i
m
,
 
s
i
d
e
,
 
C
O
D
E
2
)
;
 
 
 
 
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
p
a
t
h
_
s
e
a
r
c
h
e
s
_
w
i
t
h
i
n
(
&
r
u
l
e
s
,
 
1
)
;
 
 
 
 
 
 
 
 
l
e
t
 
a
n
s
w
e
r
e
d
 
=
 
&
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
a
n
s
w
e
r
e
d
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
a
n
s
w
e
r
e
d
,
 
&
[
u
r
g
e
n
t
[
p
a
s
s
]
,
 
s
i
d
e
[
p
a
s
s
]
]
,
 
"
p
a
s
s
 
{
p
a
s
s
}
"
)
;
 
 
 
 
 
 
 
 
s
i
m
.
f
i
n
i
s
h
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
}
}
/
/
/
 
T
h
e
 
t
a
n
k
'
s
 
r
o
u
t
e
 
f
r
o
m
 
i
t
s
 
o
w
n
 
F
i
n
d
_
P
a
t
h
 
a
t
 
u
r
g
e
n
c
y
 
2
.
 
W
i
t
h
 
b
a
t
c
h
i
n
g
 
o
n
,
/
/
/
 
t
h
e
 
s
e
a
r
c
h
 
k
e
e
p
s
 
t
h
e
 
e
n
t
r
y
 
f
a
c
t
s
 
i
t
 
r
e
a
d
s
.
f
n
 
o
w
n
_
r
o
u
t
e
(
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
,
 
r
u
l
e
s
:
 
&
R
u
l
e
S
e
t
,
 
t
a
n
k
:
 
u
6
4
)
 
-
>
 
V
e
c
<
u
8
>
 
{
 
 
 
 
l
e
t
 
r
e
q
u
e
s
t
 
=
 
s
i
m
.
c
o
d
e
2
_
l
a
d
d
e
r
_
r
e
q
u
e
s
t
(
t
a
n
k
,
 
2
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
s
i
m
.
f
o
o
t
_
f
i
n
d
_
p
a
t
h
(
&
r
e
q
u
e
s
t
,
 
r
u
l
e
s
,
 
N
o
n
e
,
 
&
m
u
t
 
F
r
a
m
e
E
f
f
e
c
t
s
:
:
d
e
f
a
u
l
t
(
)
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
F
i
n
d
_
P
a
t
h
 
r
u
n
s
"
)
;
 
 
 
 
i
f
 
l
e
t
 
S
o
m
e
(
f
a
c
t
s
)
 
=
 
s
i
m
.
e
n
t
r
y
_
f
a
c
t
s
(
)
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
f
a
c
t
s
.
i
s
_
e
m
p
t
y
(
)
,
 
"
t
h
e
 
s
e
a
r
c
h
 
k
e
p
t
 
t
h
e
 
f
a
c
t
s
 
i
t
 
r
e
a
d
"
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
t
a
n
k
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
t
a
n
k
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
t
a
n
k
.
n
a
v
i
g
a
t
i
o
n
.
p
a
t
h
_
r
e
p
l
a
y
(
)
.
d
i
r
e
c
t
i
o
n
s
(
)
.
t
o
_
v
e
c
(
)
}
/
/
/
 
A
 
F
o
o
t
'
s
 
o
w
n
 
s
e
a
r
c
h
,
 
w
h
i
c
h
 
n
o
 
p
a
s
s
 
a
n
s
w
e
r
e
d
,
 
k
e
e
p
s
 
t
h
e
 
e
n
t
r
y
 
f
a
c
t
s
 
i
t
/
/
/
 
r
e
a
d
s
 
i
n
 
t
h
e
 
b
a
t
c
h
'
s
 
t
a
b
l
e
s
,
 
a
n
d
 
i
t
s
 
n
e
x
t
 
s
e
a
r
c
h
 
e
m
p
t
i
e
s
 
t
h
e
m
 
f
i
r
s
t
:
/
/
/
 
a
f
t
e
r
 
a
 
h
u
t
 
l
a
n
d
s
 
o
n
 
t
h
e
 
t
a
n
k
'
s
 
r
o
u
t
e
,
 
i
t
 
f
i
n
d
s
 
t
h
e
 
r
o
u
t
e
 
i
t
 
f
i
n
d
s
 
w
i
t
h
/
/
/
 
b
a
t
c
h
i
n
g
 
o
f
f
.
 
D
e
b
u
g
 
b
u
i
l
d
s
 
c
o
m
p
a
r
e
 
e
v
e
r
y
 
k
e
p
t
 
f
a
c
t
 
w
i
t
h
 
t
h
e
 
w
o
r
l
d
.
#
[
t
e
s
t
]
f
n
 
a
_
f
o
o
t
s
_
o
w
n
_
s
e
a
r
c
h
_
k
e
e
p
s
_
t
h
e
_
e
n
t
r
y
_
f
a
c
t
s
_
i
t
_
r
e
a
d
s
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
r
o
u
t
e
s
 
=
 
|
b
a
t
c
h
e
d
:
 
b
o
o
l
|
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
[
t
a
n
k
,
 
_
]
)
 
=
 
j
a
m
(
&
r
u
l
e
s
)
;
 
 
 
 
 
 
 
 
i
f
 
b
a
t
c
h
e
d
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
f
i
r
s
t
 
=
 
o
w
n
_
r
o
u
t
e
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
a
n
k
)
;
 
 
 
 
 
 
 
 
/
/
 
A
 
h
u
t
 
o
n
 
t
h
e
 
r
o
u
t
e
'
s
 
s
e
c
o
n
d
 
c
e
l
l
,
 
w
h
i
c
h
 
t
h
e
 
s
e
a
r
c
h
 
r
e
a
d
 
a
s
 
c
l
e
a
r
.
 
 
 
 
 
 
 
 
l
e
t
 
(
x
,
 
y
)
 
=
 
f
i
r
s
t
[
.
.
2
]
.
i
t
e
r
(
)
.
f
o
l
d
(
(
1
0
,
 
1
0
)
,
 
|
(
x
,
 
y
)
,
 
&
s
t
e
p
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
(
d
x
,
 
d
y
)
 
=
 
c
r
a
t
e
:
:
u
t
i
l
:
:
d
i
r
e
c
t
i
o
n
:
:
D
I
R
E
C
T
I
O
N
_
D
E
L
T
A
S
[
u
s
i
z
e
:
:
f
r
o
m
(
s
t
e
p
)
]
;
 
 
 
 
 
 
 
 
 
 
 
 
(
x
 
+
 
d
x
,
 
y
 
+
 
d
y
)
 
 
 
 
 
 
 
 
}
)
;
 
 
 
 
 
 
 
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
H
U
T
"
,
 
(
x
 
a
s
 
u
1
6
,
 
y
 
a
s
 
u
1
6
)
)
;
 
 
 
 
 
 
 
 
(
f
i
r
s
t
,
 
o
w
n
_
r
o
u
t
e
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
a
n
k
)
)
 
 
 
 
}
;
 
 
 
 
l
e
t
 
s
e
r
i
a
l
 
=
 
r
o
u
t
e
s
(
f
a
l
s
e
)
;
 
 
 
 
a
s
s
e
r
t
_
n
e
!
(
s
e
r
i
a
l
.
0
,
 
s
e
r
i
a
l
.
1
,
 
"
t
h
e
 
h
u
t
 
m
o
v
e
s
 
t
h
e
 
r
o
u
t
e
"
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
r
o
u
t
e
s
(
t
r
u
e
)
,
 
s
e
r
i
a
l
)
;
}
/
/
/
 
H
o
w
e
v
e
r
 
t
h
e
 
r
e
g
i
s
t
r
a
t
i
o
n
s
 
c
h
a
n
g
e
 
b
e
t
w
e
e
n
 
p
a
s
s
e
s
,
 
a
 
F
o
o
t
 
r
e
g
i
s
t
e
r
e
d
 
a
t
/
/
/
 
e
v
e
r
y
 
p
a
s
s
 
i
s
 
t
a
k
e
n
 
w
i
t
h
i
n
 
o
n
e
 
s
w
e
e
p
 
o
f
 
t
h
e
 
i
d
s
,
 
f
r
o
m
 
a
n
y
 
t
u
r
n
.
#
[
t
e
s
t
]
f
n
 
a
_
f
o
o
t
_
r
e
g
i
s
t
e
r
e
d
_
e
v
e
r
y
_
p
a
s
s
_
g
e
t
s
_
i
t
s
_
t
u
r
n
_
w
i
t
h
i
n
_
o
n
e
_
s
w
e
e
p
(
)
 
{
 
 
 
 
l
e
t
 
(
l
i
m
i
t
,
 
t
o
p
,
 
f
o
o
t
)
 
=
 
(
3
u
s
i
z
e
,
 
3
0
u
6
4
,
 
1
7
u
6
4
)
;
 
 
 
 
l
e
t
 
m
u
t
 
s
t
a
t
e
 
=
 
0
x
2
5
4
5
_
F
4
9
1
_
4
F
6
C
_
D
D
1
D
u
6
4
;
 
 
 
 
l
e
t
 
m
u
t
 
d
r
a
w
 
=
 
|
|
 
{
 
 
 
 
 
 
 
 
s
t
a
t
e
 
^
=
 
s
t
a
t
e
 
<
<
 
1
3
;
 
 
 
 
 
 
 
 
s
t
a
t
e
 
^
=
 
s
t
a
t
e
 
>
>
 
7
;
 
 
 
 
 
 
 
 
s
t
a
t
e
 
^
=
 
s
t
a
t
e
 
<
<
 
1
7
;
 
 
 
 
 
 
 
 
s
t
a
t
e
 
 
 
 
}
;
 
 
 
 
f
o
r
 
s
t
a
r
t
 
i
n
 
0
.
.
t
o
p
 
+
 
2
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
n
e
x
t
 
=
 
s
t
a
r
t
;
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
p
a
s
s
e
s
 
=
 
0
;
 
 
 
 
 
 
 
 
l
o
o
p
 
{
 
 
 
 
 
 
 
 
 
 
 
 
p
a
s
s
e
s
 
+
=
 
1
;
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
i
d
s
:
 
V
e
c
<
u
6
4
>
 
=
 
(
1
.
.
=
t
o
p
)
.
f
i
l
t
e
r
(
|
_
|
 
d
r
a
w
(
)
 
%
 
3
 
=
=
 
0
)
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
!
i
d
s
.
c
o
n
t
a
i
n
s
(
&
f
o
o
t
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
s
.
p
u
s
h
(
f
o
o
t
)
;
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
s
.
s
o
r
t
_
u
n
s
t
a
b
l
e
(
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
p
e
n
d
i
n
g
 
=
 
i
d
s
.
i
n
t
o
_
i
t
e
r
(
)
.
m
a
p
(
|
i
d
|
 
(
i
d
,
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
t
a
k
e
_
t
u
r
n
(
p
e
n
d
i
n
g
.
c
o
l
l
e
c
t
(
)
,
 
&
m
u
t
 
n
e
x
t
,
 
l
i
m
i
t
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
0
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
n
y
(
|
&
(
i
d
,
 
_
)
|
 
i
d
 
=
=
 
f
o
o
t
)
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
r
e
a
k
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
a
s
s
e
s
 
<
=
 
t
o
p
.
d
i
v
_
c
e
i
l
(
l
i
m
i
t
 
a
s
 
u
6
4
)
 
a
s
 
u
s
i
z
e
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
f
r
o
m
 
t
u
r
n
 
{
s
t
a
r
t
}
:
 
s
t
i
l
l
 
w
a
i
t
i
n
g
 
a
f
t
e
r
 
{
p
a
s
s
e
s
}
 
p
a
s
s
e
s
"
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
A
n
 
o
r
d
e
r
 
g
i
v
e
n
 
a
t
 
o
n
c
e
 
t
o
 
m
o
r
e
 
F
o
o
t
s
 
t
h
a
n
 
a
 
p
a
s
s
 
a
n
s
w
e
r
s
:
 
t
h
e
 
f
i
r
s
t
 
p
a
s
s
/
/
/
 
a
n
s
w
e
r
s
 
t
h
e
 
l
o
w
e
s
t
 
i
d
s
;
 
e
a
c
h
 
F
o
o
t
 
i
t
 
l
e
f
t
 
o
u
t
 
s
t
i
l
l
 
w
a
i
t
s
 
w
i
t
h
 
i
t
s
 
t
i
m
e
r
/
/
/
 
r
u
n
 
o
u
t
,
 
s
o
 
i
t
 
a
s
k
s
 
a
g
a
i
n
,
 
a
n
d
 
t
h
e
 
n
e
x
t
 
p
a
s
s
 
r
o
u
t
e
s
 
i
t
.
 
A
 
s
a
v
e
 
b
e
t
w
e
e
n
 
t
h
e
/
/
/
 
p
a
s
s
e
s
 
k
e
e
p
s
 
t
h
e
 
t
u
r
n
,
 
s
o
 
t
h
e
 
l
o
a
d
e
d
 
g
a
m
e
'
s
 
n
e
x
t
 
p
a
s
s
 
r
o
u
t
e
s
 
i
t
 
a
s
 
w
e
l
l
.
#
[
t
e
s
t
]
f
n
 
a
n
_
o
r
d
e
r
_
t
o
_
m
o
r
e
_
f
o
o
t
s
_
t
h
a
n
_
a
_
p
a
s
s
_
a
n
s
w
e
r
s
_
r
o
u
t
e
s
_
o
v
e
r
_
t
w
o
_
p
a
s
s
e
s
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
g
r
i
d
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
l
e
t
 
m
u
t
 
f
o
o
t
s
 
=
 
V
e
c
:
:
n
e
w
(
)
;
 
 
 
 
f
o
r
 
y
 
i
n
 
2
.
.
1
2
 
{
 
 
 
 
 
 
 
 
f
o
r
 
x
 
i
n
 
2
.
.
2
8
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
o
o
t
s
.
p
u
s
h
(
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
T
A
N
K
"
,
 
(
x
,
 
y
)
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
a
s
s
e
r
t
!
(
f
o
o
t
s
.
l
e
n
(
)
 
>
 
S
E
A
R
C
H
E
S
_
P
E
R
_
P
A
S
S
)
;
 
 
 
 
f
o
r
 
&
i
d
 
i
n
 
&
f
o
o
t
s
 
{
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
i
d
,
 
(
1
6
,
 
2
8
)
)
;
 
 
 
 
}
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
l
e
t
 
p
e
n
d
i
n
g
 
=
 
|
s
i
m
:
 
&
S
i
m
u
l
a
t
i
o
n
|
 
-
>
 
V
e
c
<
u
6
4
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
i
d
s
:
 
V
e
c
<
u
6
4
>
 
=
 
s
i
m
.
p
e
n
d
i
n
g
_
p
a
t
h
_
s
e
a
r
c
h
_
a
c
t
o
r
_
i
d
s
(
)
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
 
 
 
 
i
d
s
.
s
o
r
t
_
u
n
s
t
a
b
l
e
(
)
;
 
 
 
 
 
 
 
 
i
d
s
.
d
e
d
u
p
(
)
;
 
 
 
 
 
 
 
 
i
d
s
 
 
 
 
}
;
 
 
 
 
l
e
t
 
r
o
u
t
e
d
 
=
 
|
s
i
m
:
 
&
S
i
m
u
l
a
t
i
o
n
,
 
i
d
:
 
u
6
4
|
 
{
 
 
 
 
 
 
 
 
l
e
t
 
f
o
o
t
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
i
d
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
!
f
o
o
t
 
 
 
 
 
 
 
 
 
 
 
 
.
n
a
v
i
g
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
.
p
a
t
h
_
r
e
p
l
a
y
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
m
a
i
n
i
n
g
_
d
i
r
e
c
t
i
o
n
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
i
s
_
e
m
p
t
y
(
)
 
 
 
 
}
;
 
 
 
 
f
o
r
 
_
 
i
n
 
0
.
.
1
0
 
{
 
 
 
 
 
 
 
 
i
f
 
p
e
n
d
i
n
g
(
&
s
i
m
)
 
=
=
 
f
o
o
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
b
r
e
a
k
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
i
m
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
}
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
p
e
n
d
i
n
g
(
&
s
i
m
)
,
 
f
o
o
t
s
,
 
"
t
h
e
 
w
h
o
l
e
 
o
r
d
e
r
 
r
e
g
i
s
t
e
r
s
 
a
t
 
o
n
c
e
"
)
;
 
 
 
 
s
i
m
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
&
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
l
e
t
 
(
a
n
s
w
e
r
e
d
,
 
l
e
f
t
_
o
u
t
)
 
=
 
f
o
o
t
s
.
s
p
l
i
t
_
a
t
(
S
E
A
R
C
H
E
S
_
P
E
R
_
P
A
S
S
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
a
n
s
w
e
r
e
d
,
 
a
n
s
w
e
r
e
d
)
;
 
 
 
 
l
e
t
 
f
r
a
m
e
 
=
 
s
i
m
.
s
e
s
s
i
o
n
.
b
i
n
a
r
y
_
f
r
a
m
e
(
)
 
a
s
 
i
3
2
;
 
 
 
 
f
o
r
 
&
i
d
 
i
n
 
l
e
f
t
_
o
u
t
 
{
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
p
e
n
d
i
n
g
(
&
s
i
m
)
.
c
o
n
t
a
i
n
s
(
&
i
d
)
,
 
"
{
i
d
}
 
a
s
k
s
 
a
g
a
i
n
"
)
;
 
 
 
 
 
 
 
 
l
e
t
 
f
o
o
t
 
=
 
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
i
d
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
f
o
o
t
.
n
a
v
i
g
a
t
i
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
a
t
h
_
r
u
n
t
i
m
e
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
o
v
e
m
e
n
t
_
t
i
m
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
x
p
i
r
e
d
(
f
r
a
m
e
)
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
!
r
o
u
t
e
d
(
&
s
i
m
,
 
i
d
)
,
 
"
{
i
d
}
 
w
a
i
t
s
"
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
b
y
t
e
s
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
s
a
v
e
(
&
s
i
m
,
 
0
,
 
0
,
 
"
p
a
t
h
_
b
a
t
c
h
_
t
u
r
n
s
"
,
 
0
)
;
 
 
 
 
l
e
t
 
m
u
t
 
r
e
s
t
o
r
e
d
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
s
n
a
p
s
h
o
t
:
:
G
a
m
e
S
n
a
p
s
h
o
t
:
:
l
o
a
d
(
&
b
y
t
e
s
)
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
t
h
e
 
s
a
v
e
 
l
o
a
d
s
"
)
 
 
 
 
 
 
 
 
.
s
i
m
;
 
 
 
 
r
e
s
t
o
r
e
d
.
r
e
s
t
o
r
e
_
a
f
t
e
r
_
s
n
a
p
s
h
o
t
_
l
o
a
d
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
/
/
 
A
 
s
a
v
e
 
c
a
r
r
i
e
s
 
n
o
 
m
a
p
:
 
t
h
e
 
l
o
a
d
 
r
e
-
i
n
s
t
a
l
l
s
 
t
h
e
 
a
r
e
n
a
'
s
 
c
e
l
l
s
.
 
 
 
 
l
e
t
 
r
e
s
t
o
r
e
d
_
g
r
i
d
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
a
r
e
n
a
_
f
i
x
t
u
r
e
:
:
f
l
a
t
_
g
r
o
u
n
d
(
&
m
u
t
 
r
e
s
t
o
r
e
d
,
 
&
r
u
l
e
s
)
;
 
 
 
 
r
e
s
t
o
r
e
d
 
 
 
 
 
 
 
 
.
o
v
e
r
l
a
y
_
g
r
i
d
 
 
 
 
 
 
 
 
.
g
e
t
_
o
r
_
i
n
s
e
r
t
_
w
i
t
h
(
|
|
 
O
v
e
r
l
a
y
G
r
i
d
:
:
n
e
w
(
3
2
,
 
3
2
)
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
r
e
s
t
o
r
e
d
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
n
e
x
t
_
t
u
r
n
,
 
 
 
 
 
 
 
 
a
n
s
w
e
r
e
d
[
S
E
A
R
C
H
E
S
_
P
E
R
_
P
A
S
S
 
-
 
1
]
 
+
 
1
 
 
 
 
)
;
 
 
 
 
f
o
r
 
(
g
a
m
e
,
 
g
r
i
d
)
 
i
n
 
[
(
&
m
u
t
 
s
i
m
,
 
&
g
r
i
d
)
,
 
(
&
m
u
t
 
r
e
s
t
o
r
e
d
,
 
&
r
e
s
t
o
r
e
d
_
g
r
i
d
)
]
 
{
 
 
 
 
 
 
 
 
g
a
m
e
.
a
d
v
a
n
c
e
_
t
i
c
k
(
&
[
]
,
 
S
o
m
e
(
&
r
u
l
e
s
)
,
 
S
o
m
e
(
g
r
i
d
)
,
 
N
o
n
e
,
 
6
7
)
;
 
 
 
 
 
 
 
 
l
e
t
 
b
a
t
c
h
 
=
 
g
a
m
e
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
;
 
 
 
 
 
 
 
 
f
o
r
 
&
i
d
 
i
n
 
l
e
f
t
_
o
u
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
b
a
t
c
h
.
a
n
s
w
e
r
e
d
.
c
o
n
t
a
i
n
s
(
&
i
d
)
,
 
"
t
h
e
 
n
e
x
t
 
p
a
s
s
 
a
n
s
w
e
r
s
 
{
i
d
}
"
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
r
o
u
t
e
d
(
g
a
m
e
,
 
i
d
)
,
 
"
{
i
d
}
 
r
o
u
t
e
s
"
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}
/
/
/
 
A
 
r
e
q
u
e
s
t
 
t
h
a
t
 
h
e
a
d
s
 
f
o
r
 
t
h
e
 
F
o
o
t
'
s
 
o
w
n
 
c
e
l
l
 
n
e
v
e
r
 
w
a
i
t
s
 
(
#
2
4
4
8
)
:
 
a
 
t
a
n
k
/
/
/
 
a
n
d
 
a
n
 
i
n
f
a
n
t
r
y
m
a
n
 
s
e
n
t
 
t
o
 
t
h
e
 
c
e
l
l
s
 
t
h
e
y
 
s
t
a
n
d
 
i
n
 
s
e
a
r
c
h
 
i
n
 
t
h
e
 
s
a
m
e
/
/
/
 
c
a
l
l
,
 
w
h
i
l
e
 
o
n
e
s
 
s
e
n
t
 
t
e
n
 
c
e
l
l
s
 
e
a
s
t
 
w
a
i
t
.
#
[
t
e
s
t
]
f
n
 
a
_
r
e
q
u
e
s
t
_
f
o
r
_
t
h
e
_
f
o
o
t
s
_
o
w
n
_
c
e
l
l
_
d
o
e
s
_
n
o
t
_
w
a
i
t
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
_
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
l
e
t
 
m
u
t
 
h
e
r
e
 
=
 
V
e
c
:
:
n
e
w
(
)
;
 
 
 
 
l
e
t
 
m
u
t
 
a
w
a
y
 
=
 
V
e
c
:
:
n
e
w
(
)
;
 
 
 
 
f
o
r
 
(
t
y
p
e
_
n
a
m
e
,
 
y
)
 
i
n
 
[
(
"
T
A
N
K
"
,
 
1
0
)
,
 
(
"
E
1
"
,
 
1
4
)
]
 
{
 
 
 
 
 
 
 
 
l
e
t
 
i
d
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
y
p
e
_
n
a
m
e
,
 
(
1
0
,
 
y
)
)
;
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
i
d
,
 
(
1
0
,
 
y
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
d
e
s
t
i
n
a
t
i
o
n
 
=
 
 
 
 
 
 
 
 
 
 
 
 
n
o
_
q
u
e
u
e
_
d
e
s
t
i
n
a
t
i
o
n
(
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
.
g
e
t
(
i
d
)
.
u
n
w
r
a
p
(
)
)
.
e
x
p
e
c
t
(
"
a
 
d
e
s
t
i
n
a
t
i
o
n
"
)
;
 
 
 
 
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
 
 
 
 
(
d
e
s
t
i
n
a
t
i
o
n
.
x
 
/
 
2
5
6
,
 
d
e
s
t
i
n
a
t
i
o
n
.
y
 
/
 
2
5
6
)
,
 
 
 
 
 
 
 
 
 
 
 
 
(
1
0
,
 
i
3
2
:
:
f
r
o
m
(
y
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
{
t
y
p
e
_
n
a
m
e
}
"
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
h
e
r
e
.
p
u
s
h
(
i
d
)
;
 
 
 
 
 
 
 
 
l
e
t
 
i
d
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
y
p
e
_
n
a
m
e
,
 
(
1
0
,
 
y
 
+
 
2
)
)
;
 
 
 
 
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
i
d
,
 
(
2
0
,
 
y
 
+
 
2
)
)
;
 
 
 
 
 
 
 
 
a
w
a
y
.
p
u
s
h
(
i
d
)
;
 
 
 
 
}
 
 
 
 
l
e
t
 
r
e
q
u
e
s
t
s
 
=
 
[
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
,
 
C
O
D
E
2
]
;
 
 
 
 
f
o
r
 
r
e
q
u
e
s
t
 
i
n
 
r
e
q
u
e
s
t
s
 
{
 
 
 
 
 
 
 
 
f
o
r
 
(
&
h
e
r
e
,
 
&
a
w
a
y
)
 
i
n
 
h
e
r
e
.
i
t
e
r
(
)
.
z
i
p
(
&
a
w
a
y
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
d
e
f
e
r
 
=
 
|
i
d
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
q
u
e
s
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
!
d
e
f
e
r
(
h
e
r
e
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
"
{
h
e
r
e
}
:
 
{
r
e
q
u
e
s
t
:
?
}
 
t
o
w
a
r
d
 
i
t
s
 
o
w
n
 
c
e
l
l
 
r
u
n
s
 
n
o
w
"
 
 
 
 
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
 
 
 
 
a
s
s
e
r
t
!
(
d
e
f
e
r
(
a
w
a
y
)
,
 
"
{
a
w
a
y
}
:
 
{
r
e
q
u
e
s
t
:
?
}
 
t
e
n
 
c
e
l
l
s
 
e
a
s
t
 
w
a
i
t
s
"
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
l
e
t
 
w
a
i
t
i
n
g
:
 
V
e
c
<
_
>
 
=
 
r
e
q
u
e
s
t
s
 
 
 
 
 
 
 
 
.
i
n
t
o
_
i
t
e
r
(
)
 
 
 
 
 
 
 
 
.
f
l
a
t
_
m
a
p
(
|
r
e
q
u
e
s
t
|
 
a
w
a
y
.
i
t
e
r
(
)
.
m
a
p
(
m
o
v
e
 
|
&
i
d
|
 
(
i
d
,
 
r
e
q
u
e
s
t
)
)
)
 
 
 
 
 
 
 
 
.
c
o
l
l
e
c
t
(
)
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
p
e
n
d
i
n
g
,
 
w
a
i
t
i
n
g
)
;
}
/
/
/
 
A
n
 
o
w
n
-
c
e
l
l
 
r
e
q
u
e
s
t
 
t
h
a
t
 
i
s
 
t
h
e
 
F
o
o
t
'
s
 
f
i
r
s
t
 
i
n
 
a
 
f
r
a
m
e
 
c
l
a
i
m
s
 
t
h
e
 
p
a
s
s
'
s
/
/
/
 
a
n
s
w
e
r
,
 
a
s
 
a
n
y
 
f
i
r
s
t
 
r
e
q
u
e
s
t
 
d
o
e
s
:
 
a
 
l
a
t
e
r
 
r
e
q
u
e
s
t
 
t
o
w
a
r
d
 
a
n
o
t
h
e
r
 
c
e
l
l
/
/
/
 
t
h
a
t
 
f
r
a
m
e
 
w
a
i
t
s
,
 
a
n
d
 
a
 
l
a
t
e
r
 
o
w
n
-
c
e
l
l
 
o
n
e
 
s
t
i
l
l
 
r
u
n
s
.
#
[
t
e
s
t
]
f
n
 
a
n
_
o
w
n
_
c
e
l
l
_
r
e
q
u
e
s
t
_
c
l
a
i
m
s
_
t
h
e
_
f
r
a
m
e
s
_
a
n
s
w
e
r
(
)
 
{
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
(
m
u
t
 
s
i
m
,
 
_
)
 
=
 
a
r
e
n
a
(
&
r
u
l
e
s
)
;
 
 
 
 
s
i
m
.
b
a
t
c
h
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
)
;
 
 
 
 
l
e
t
 
t
a
n
k
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
T
A
N
K
"
,
 
(
1
0
,
 
1
0
)
)
;
 
 
 
 
l
e
t
 
d
e
f
e
r
 
=
 
|
s
i
m
:
 
&
m
u
t
 
S
i
m
u
l
a
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
w
o
r
l
d
:
:
S
i
m
u
l
a
t
i
o
n
:
:
d
e
f
e
r
_
p
a
t
h
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
m
u
t
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
o
v
e
r
l
a
y
_
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
 
 
 
 
W
a
i
t
i
n
g
R
e
q
u
e
s
t
:
:
N
o
Q
u
e
u
e
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
;
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
a
n
k
,
 
(
2
0
,
 
1
0
)
)
;
 
 
 
 
a
s
s
e
r
t
!
(
d
e
f
e
r
(
&
m
u
t
 
s
i
m
)
,
 
"
a
 
r
e
q
u
e
s
t
 
t
e
n
 
c
e
l
l
s
 
e
a
s
t
 
w
a
i
t
s
"
)
;
 
 
 
 
s
i
m
.
a
n
s
w
e
r
_
b
a
t
c
h
e
d
_
p
a
t
h
_
s
e
a
r
c
h
e
s
(
&
r
u
l
e
s
)
;
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
a
n
k
,
 
(
1
0
,
 
1
0
)
)
;
 
 
 
 
a
s
s
e
r
t
!
(
!
d
e
f
e
r
(
&
m
u
t
 
s
i
m
)
,
 
"
t
h
e
 
o
w
n
-
c
e
l
l
 
r
e
q
u
e
s
t
 
r
u
n
s
 
n
o
w
"
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
s
i
m
.
p
a
t
h
_
b
a
t
c
h
.
a
s
_
r
e
f
(
)
.
u
n
w
r
a
p
(
)
.
r
e
a
d
y
[
&
t
a
n
k
]
.
c
l
a
i
m
e
d
,
 
 
 
 
 
 
 
 
"
a
n
d
 
c
l
a
i
m
s
 
t
h
e
 
f
r
a
m
e
'
s
 
a
n
s
w
e
r
"
 
 
 
 
)
;
 
 
 
 
a
s
s
e
r
t
!
(
!
d
e
f
e
r
(
&
m
u
t
 
s
i
m
)
,
 
"
a
 
s
e
c
o
n
d
 
o
w
n
-
c
e
l
l
 
r
e
q
u
e
s
t
 
r
u
n
s
 
t
o
o
"
)
;
 
 
 
 
s
e
n
d
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
t
a
n
k
,
 
(
2
0
,
 
1
0
)
)
;
 
 
 
 
a
s
s
e
r
t
!
(
 
 
 
 
 
 
 
 
d
e
f
e
r
(
&
m
u
t
 
s
i
m
)
,
 
 
 
 
 
 
 
 
"
a
 
l
a
t
e
r
 
r
e
q
u
e
s
t
 
e
a
s
t
 
w
a
i
t
s
 
f
o
r
 
t
h
e
 
n
e
x
t
 
b
a
t
c
h
"
 
 
 
 
)
;
}
/
/
/
 
A
S
t
a
r
 
`
0
x
0
0
4
2
C
A
E
4
`
 
a
s
k
s
 
F
o
o
t
+
0
x
3
2
0
 
(
`
0
x
0
0
4
D
A
1
D
0
`
)
:
 
a
 
m
o
v
e
r
 
a
l
l
o
w
e
d
 
t
o
 
l
e
a
v
e
/
/
/
 
t
h
e
 
m
a
p
 
(
h
e
r
e
 
T
e
c
h
n
o
+
0
x
3
D
4
)
 
r
e
a
c
h
e
s
 
t
h
e
 
c
e
l
l
 
A
*
 
a
c
r
o
s
s
 
z
o
n
e
s
,
 
w
h
e
r
e
 
a
n
y
/
/
/
 
o
t
h
e
r
 
m
o
v
e
r
 
s
t
o
p
s
 
a
t
 
t
h
e
 
r
e
f
u
s
a
l
 
`
0
x
0
0
4
2
C
B
3
2
.
.
0
x
0
0
4
2
C
B
3
F
`
.
#
[
t
e
s
t
]
f
n
 
a
_
m
o
v
e
r
_
a
l
l
o
w
e
d
_
t
o
_
l
e
a
v
e
_
t
h
e
_
m
a
p
_
s
e
a
r
c
h
e
s
_
a
c
r
o
s
s
_
z
o
n
e
s
(
)
 
{
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
m
a
p
:
:
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
:
:
z
o
n
e
_
c
l
a
s
s
;
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
s
i
m
:
:
p
a
t
h
f
i
n
d
i
n
g
:
:
B
l
o
c
k
e
r
N
e
i
g
h
b
o
r
C
o
u
n
t
s
;
 
 
 
 
u
s
e
 
c
r
a
t
e
:
:
s
i
m
:
:
p
a
t
h
f
i
n
d
i
n
g
:
:
z
o
n
e
_
s
e
a
r
c
h
:
:
P
a
t
h
S
e
a
r
c
h
F
a
i
l
u
r
e
 
a
s
 
S
e
a
r
c
h
;
 
 
 
 
l
e
t
 
r
u
l
e
s
 
=
 
r
u
l
e
s
(
)
;
 
 
 
 
l
e
t
 
m
u
t
 
s
i
m
 
=
 
c
r
a
t
e
:
:
s
i
m
:
:
a
r
e
n
a
_
f
i
x
t
u
r
e
:
:
r
i
v
a
l
_
a
r
e
n
a
_
w
i
t
h
_
s
i
z
e
(
&
r
u
l
e
s
,
 
7
,
 
9
)
;
 
 
 
 
/
/
 
A
 
r
i
d
g
e
 
d
o
w
n
 
t
h
e
 
m
i
d
d
l
e
 
c
o
l
u
m
n
 
s
p
l
i
t
s
 
t
h
e
 
g
r
o
u
n
d
 
i
n
t
o
 
t
w
o
 
z
o
n
e
s
.
 
 
 
 
l
e
t
 
t
e
r
r
a
i
n
 
=
 
s
i
m
.
r
e
s
o
l
v
e
d
_
t
e
r
r
a
i
n
.
a
s
_
m
u
t
(
)
.
e
x
p
e
c
t
(
"
a
r
e
n
a
 
t
e
r
r
a
i
n
"
)
;
 
 
 
 
f
o
r
 
r
y
 
i
n
 
0
.
.
9
 
{
 
 
 
 
 
 
 
 
t
e
r
r
a
i
n
 
 
 
 
 
 
 
 
 
 
 
 
.
c
e
l
l
_
m
u
t
_
f
o
r
_
t
e
s
t
(
4
,
 
r
y
)
 
 
 
 
 
 
 
 
 
 
 
 
.
e
x
p
e
c
t
(
"
a
r
e
n
a
 
c
e
l
l
"
)
 
 
 
 
 
 
 
 
 
 
 
 
.
z
o
n
e
_
t
y
p
e
 
=
 
z
o
n
e
_
c
l
a
s
s
:
:
I
M
P
A
S
S
A
B
L
E
;
 
 
 
 
}
 
 
 
 
s
i
m
.
z
o
n
e
_
g
r
i
d
 
=
 
N
o
n
e
;
 
 
 
 
c
r
a
t
e
:
:
s
i
m
:
:
a
r
e
n
a
_
f
i
x
t
u
r
e
:
:
s
u
p
p
l
y
_
n
a
t
i
v
e
_
m
a
p
(
&
m
u
t
 
s
i
m
)
;
 
 
 
 
l
e
t
 
t
a
n
k
 
=
 
s
p
a
w
n
(
&
m
u
t
 
s
i
m
,
 
&
r
u
l
e
s
,
 
"
T
A
N
K
"
,
 
(
1
,
 
4
)
)
;
 
 
 
 
l
e
t
 
g
o
a
l
 
=
 
D
r
i
v
e
C
o
o
r
d
:
:
c
e
l
l
(
7
,
 
4
,
 
0
)
;
 
 
 
 
l
e
t
 
r
e
q
u
e
s
t
 
=
 
F
o
o
t
P
a
t
h
R
e
q
u
e
s
t
:
:
t
r
a
c
k
(
 
 
 
 
 
 
 
 
&
s
i
m
.
s
u
b
s
t
r
a
t
e
.
e
n
t
i
t
i
e
s
,
 
 
 
 
 
 
 
 
t
a
n
k
,
 
 
 
 
 
 
 
 
g
o
a
l
,
 
 
 
 
 
 
 
 
0
,
 
 
 
 
 
 
 
 
s
i
m
.
p
l
a
y
f
i
e
l
d
_
b
o
u
n
d
s
(
)
,
 
 
 
 
)
 
 
 
 
.
e
x
p
e
c
t
(
"
l
i
v
e
 
t
a
n
k
"
)
;
 
 
 
 
l
e
t
 
g
r
i
d
 
=
 
s
i
m
.
p
a
t
h
_
g
r
i
d
_
s
n
a
p
s
h
o
t
(
)
.
e
x
p
e
c
t
(
"
g
r
i
d
"
)
;
 
 
 
 
l
e
t
 
c
o
u
n
t
s
 
=
 
B
l
o
c
k
e
r
N
e
i
g
h
b
o
r
C
o
u
n
t
s
:
:
n
e
w
(
9
,
 
9
)
;
 
 
 
 
l
e
t
 
s
e
a
r
c
h
 
=
 
|
s
i
m
:
 
&
S
i
m
u
l
a
t
i
o
n
|
 
{
 
 
 
 
 
 
 
 
s
i
m
.
f
o
o
t
_
c
o
r
e
_
s
e
a
r
c
h
(
 
 
 
 
 
 
 
 
 
 
 
 
&
r
e
q
u
e
s
t
,
 
 
 
 
 
 
 
 
 
 
 
 
g
o
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
&
r
u
l
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
&
g
r
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
&
c
o
u
n
t
s
,
 
 
 
 
 
 
 
 
 
 
 
 
M
o
v
e
r
L
i
f
t
:
:
M
a
r
k
e
d
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
,
            None,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
.
0
 
 
 
 
}
;
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
 
 
 
 
 
 
 
 
s
e
a
r
c
h
(
&
s
i
m
)
,
 
 
 
 
 
 
 
 
E
r
r
(
M
o
v
e
P
a
t
h
F
a
i
l
u
r
e
:
:
S
e
a
r
c
h
(
S
e
a
r
c
h
:
:
N
a
t
i
v
e
E
n
t
r
y
R
e
j
e
c
t
e
d
)
)
 
 
 
 
)
;
 
 
 
 
s
i
m
.
s
u
b
s
t
r
a
t
e
 
 
 
 
 
 
 
 
.
e
n
t
i
t
i
e
s
 
 
 
 
 
 
 
 
.
g
e
t
_
m
u
t
(
t
a
n
k
)
 
 
 
 
 
 
 
 
.
u
n
w
r
a
p
(
)
 
 
 
 
 
 
 
 
.
s
e
l
d
o
m
 
 
 
 
 
 
 
 
.
m
i
s
s
i
o
n
_
o
n
l
y
 
 
 
 
 
 
 
 
.
m
a
r
k
(
)
;
 
 
 
 
/
/
 
T
h
e
 
p
l
a
i
n
 
A
*
 
d
o
e
s
 
n
o
t
 
r
e
a
d
 
t
h
e
 
z
o
n
e
s
,
 
a
n
d
 
t
h
i
s
 
r
i
d
g
e
 
i
s
 
o
n
l
y
 
t
h
e
i
r
s
.
 
 
 
 
l
e
t
 
m
u
t
 
c
e
l
l
 
=
 
(
1
,
 
4
)
;
 
 
 
 
f
o
r
 
d
i
r
e
c
t
i
o
n
 
i
n
 
s
e
a
r
c
h
(
&
s
i
m
)
.
e
x
p
e
c
t
(
"
p
l
a
i
n
 
A
*
"
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
d
x
,
 
d
y
)
 
=
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
u
t
i
l
:
:
d
i
r
e
c
t
i
o
n
:
:
d
i
r
e
c
t
i
o
n
_
d
e
l
t
a
(
d
i
r
e
c
t
i
o
n
 
a
s
 
u
8
)
.
e
x
p
e
c
t
(
"
c
o
m
p
a
s
s
 
s
t
e
p
"
)
;
 
 
 
 
 
 
 
 
c
e
l
l
 
=
 
(
c
e
l
l
.
0
 
+
 
d
x
,
 
c
e
l
l
.
1
 
+
 
d
y
)
;
 
 
 
 
}
 
 
 
 
a
s
s
e
r
t
_
e
q
!
(
c
e
l
l
,
 
(
7
,
 
4
)
)
;
}
/// The scene's rules, before the `[VERA]` section.
fn scene_ini() -> IniFile {
    // This synthetic scene needs native buildable Clear ground and the
    // explicitly intended one-cell HUT foundation in the fixed ART reader.
    crate::sim::arena_fixture::clear_ground_ini(
        "[VehicleTypes]\n0=TANK\n1=STUCK\n2=GUNTANK\n[InfantryTypes]\n0=E1\n\
         [BuildingTypes]\n0=HUT\n\
         [TANK]\nStrength=300\nSpeed=6\n\
         Locomotor={4A582741-9839-11D1-B709-00A024DDAFD1}\n\
         [STUCK]\nStrength=300\nSpeed=0\n\
         Locomotor={4A582741-9839-11D1-B709-00A024DDAFD1}\n\
         [GUNTANK]\nStrength=300\nSpeed=6\nPrimary=TankGun\n\
         Locomotor={4A582741-9839-11D1-B709-00A024DDAFD1}\n\
         [TankGun]\nDamage=10\nROF=20\nRange=4\nProjectile=InvisibleAll\nWarhead=HITWH\n\
         [InvisibleAll]\nInviso=yes\nAA=yes\nAG=yes\n\
         [HITWH]\nVerses=100%,100%,100%,100%,100%,100%,100%,100%,100%,100%,100%\n\
         [E1]\nStrength=100\nSpeed=4\n\
         Locomotor={4A582744-9839-11D1-B709-00A024DDAFD1}\n\
         [HUT]\nStrength=100\n",
    )
}

/// The rules with VERA's shared goal field switched on.
fn shared_goal_rules() -> RuleSet {
    let mut ini = scene_ini();
    ini.merge(&IniFile::from_str("[VERA]\nSharedGoalField=1\n"));
    RuleSet::from_ini_with_fixed_art_for_test(&ini, &IniFile::from_str("[HUT]\nFoundation=1x1\n"))
        .expect("batch rules")
}

/// The cells the two movers of the shared goal scene start from.
const SHARED_GOAL_STARTS: [(u16, u16); 2] = [(2, 2), (2, 40)];
/// The cell both of them head for.
const SHARED_GOAL: (u16, u16) = (60, 60);
/// The size of the big scene's map.
const FAR_SIZE: u16 = 160;
/// The cells the eight movers of the big scene start from.
const FAR_STARTS: [(u16, u16); 8] = [
    (2, 2),
    (2, 20),
    (2, 40),
    (2, 60),
    (20, 2),
    (20, 20),
    (20, 40),
    (20, 60),
];
/// The cell they head for: far enough that eight movers repay the build of
/// a field and two do not.
const FAR_GOAL: (u16, u16) = (102, 102);

/// Tanks in an open arena, all heading for one cell.
fn shared_goal_scene(
    rules: &RuleSet,
    size: u16,
    starts: &[(u16, u16)],
    goal: (u16, u16),
) -> (Simulation, Vec<u64>) {
    let mut sim = crate::sim::arena_fixture::rival_arena_with_size(rules, 0x4D3920, size);
    sim.overlay_grid = Some(OverlayGrid::new(size, size));
    let mut movers = Vec::new();
    for cell in starts {
        let id = spawn(&mut sim, rules, "TANK", *cell);
        send(&mut sim, rules, id, goal);
        movers.push(id);
    }
    (sim, movers)
}

/// What one pass of the shared goal field did.
#[derive(Clone, Debug)]
struct SharedPass {
    /// The cells the pass's searches expanded.
    steps: u64,
    /// The shared fields the pass used, and the ones it built.
    fields: u32,
    builds: u32,
    /// The cells the builds visited.
    build_cells: u64,
    /// Each mover's route and the cell it starts from.
    routes: Vec<(Vec<i32>, (u16, u16))>,
}

/// What the pass just did, read from the batch.
fn read_pass(sim: &Simulation, movers: &[u64], starts: &[(u16, u16)]) -> SharedPass {
    let stats = sim.path_batch_stats().expect("the pass's stats");
    let batch = sim.path_batch.as_ref().expect("the batch");
    let routes = movers
        .iter()
        .zip(starts)
        .map(|(id, start)| {
            let slot = batch.ready.get(id).expect("the mover's slot");
            let answer = slot.answer.as_ref().expect("the mover's answer");
            (answer.found.as_ref().expect("a route").clone(), *start)
        })
        .collect();
    SharedPass {
        steps: stats.steps,
        fields: stats.shared_fields,
        builds: stats.shared_field_builds,
        build_cells: stats.shared_field_build_cells,
        routes,
    }
}

/// A pass over `sim`: the movers register, the pass answers them, and the
/// answers expire as a Foot's own turn would take them.
fn run_pass(
    sim: &mut Simulation,
    rules: &RuleSet,
    movers: &[u64],
    starts: &[(u16, u16)],
) -> SharedPass {
    sim.batch_path_searches();
    for id in movers {
        assert!(crate::sim::world::Simulation::defer_path_search(
            &mut sim.path_batch,
            &sim.resolved_terrain,
            &sim.overlay_grid,
            &sim.substrate.entities,
            *id,
            WaitingRequest::NoQueue
        ));
    }
    sim.answer_batched_path_searches(rules);
    let pass = read_pass(sim, movers, starts);
    sim.finish_batched_path_searches();
    pass
}

/// One pass over the scene.
fn shared_goal_pass(
    rules: &RuleSet,
    size: u16,
    starts: &[(u16, u16)],
    goal: (u16, u16),
) -> SharedPass {
    let (mut sim, movers) = shared_goal_scene(rules, size, starts, goal);
    run_pass(&mut sim, rules, &movers, starts)
}

/// The cell a route of compass steps reaches from its start.
fn route_end(start: (u16, u16), route: &[i32]) -> (i32, i32) {
    let mut cell = (i32::from(start.0), i32::from(start.1));
    for direction in route {
        let (dx, dy) =
            crate::util::direction::direction_delta(*direction as u8).expect("a compass step");
        cell = (cell.0 + dx, cell.1 + dy);
    }
    cell
}

/// The goal both movers head for, as the route's end.
fn goal_end() -> (i32, i32) {
    (i32::from(SHARED_GOAL.0), i32::from(SHARED_GOAL.1))
}

/// Two movers heading for one cell share the field: the pass expands no
/// cells, and both movers get a route that reaches the goal.
#[test]
fn two_movers_toward_one_goal_share_a_field() {
    let rules = shared_goal_rules();
    assert!(rules.shared_goal_field(), "the rules ask for the field");
    let pass = shared_goal_pass(&rules, 64, &SHARED_GOAL_STARTS, SHARED_GOAL);
    assert_eq!(pass.fields, 1, "the pass served the goal with one field");
    assert_eq!(pass.builds, 1, "the pass built the field");
    assert!(pass.build_cells > 0, "the build visited cells");
    assert_eq!(pass.steps, 0, "the walk down the field expands no cells");
    for (route, start) in &pass.routes {
        assert_eq!(
            route_end(*start, route),
            goal_end(),
            "the route reaches the goal"
        );
    }
}

/// With the switch off, the pass searches as it always did.
#[test]
fn the_shared_goal_field_is_off_until_the_rules_ask_for_it() {
    let rules = rules();
    assert!(!rules.shared_goal_field(), "the switch is off by default");
    let pass = shared_goal_pass(&rules, 64, &SHARED_GOAL_STARTS, SHARED_GOAL);
    assert_eq!(pass.fields, 0, "no field without the switch");
    assert_eq!(pass.builds, 0, "no build without the switch");
    assert!(pass.steps > 0, "the pass expanded cells");
    for (route, start) in &pass.routes {
        assert_eq!(
            route_end(*start, route),
            goal_end(),
            "the route reaches the goal"
        );
    }
}

/// The field is kept while the ground plane holds: the second pass builds
/// no field, and its searches expand no cells either.
#[test]
fn the_shared_goal_field_is_kept_while_the_ground_plane_holds() {
    let rules = shared_goal_rules();
    let (mut sim, movers) = shared_goal_scene(&rules, 64, &SHARED_GOAL_STARTS, SHARED_GOAL);
    let first = run_pass(&mut sim, &rules, &movers, &SHARED_GOAL_STARTS);
    assert_eq!(first.builds, 1, "the first pass built the field");
    let second = run_pass(&mut sim, &rules, &movers, &SHARED_GOAL_STARTS);
    assert_eq!(second.fields, 1, "the second pass used the field");
    assert_eq!(second.builds, 0, "the second pass kept the field");
    assert_eq!(second.build_cells, 0, "the second pass built nothing");
    assert_eq!(second.steps, 0, "the second pass expanded no cells");
}

/// The field is dropped when the ground plane moves: a cell that closes
/// changes the plane, so the next pass builds a new field.
#[test]
fn the_shared_goal_field_is_dropped_when_the_ground_plane_moves() {
    let rules = shared_goal_rules();
    let (mut sim, movers) = shared_goal_scene(&rules, 64, &SHARED_GOAL_STARTS, SHARED_GOAL);
    let first = run_pass(&mut sim, &rules, &movers, &SHARED_GOAL_STARTS);
    assert_eq!(first.builds, 1, "the first pass built the field");
    let grid = sim.path_grid.as_mut().expect("the grid");
    std::sync::Arc::make_mut(grid).block_structure_cell(30, 30);
    let second = run_pass(&mut sim, &rules, &movers, &SHARED_GOAL_STARTS);
    assert_eq!(
        second.fields, 1,
        "the second pass served the goal with one field"
    );
    assert_eq!(
        second.builds, 1,
        "the plane moved, so the field was built again"
    );
}

/// A code-2 re-path keeps the stock search: its urgency makes the search
/// route around a jammed cell, which the field's step count does not know.
#[test]
fn a_code2_repath_keeps_the_stock_search() {
    let rules = shared_goal_rules();
    let (mut sim, movers) = shared_goal_scene(&rules, 64, &SHARED_GOAL_STARTS, SHARED_GOAL);
    let grid = sim.path_grid_snapshot().expect("the grid");
    let bounds = sim.playfield_bounds();
    let destination = DriveCoord {
        x: i32::from(SHARED_GOAL.0) * 256,
        y: i32::from(SHARED_GOAL.1) * 256,
        z: 0,
    };
    sim.batch_path_searches();
    // One ordinary registration and one code-2 re-path ask for the same goal.
    // What is being pinned here is that the field serves the ordinary request
    // and not the code-2 one.
    let requests: Vec<Option<FootPathRequest>> = movers
        .iter()
        .enumerate()
        .map(|(index, id)| {
            FootPathRequest::track(
                &sim.substrate.entities,
                *id,
                destination,
                index as u8,
                bounds,
            )
        })
        .collect();
    // Give the pass a field by asking for the same goal with the demand of
    // a real mass order; the two registrations then use that held field.
    let demand = BTreeMap::from([(goal_cell(destination), 4096u32)]);
    sim.shared_goal_fields(&requests[..1], &grid, &rules, &demand);
    let (fields, counts) = sim.shared_goal_fields(&requests, &grid, &rules, &demand);
    assert_eq!(counts.used, 1, "the field serves the ordinary request");
    assert!(fields[0].is_some(), "the ordinary request gets the field");
    assert!(
        fields[1].is_none(),
        "the code-2 re-path keeps the stock search"
    );
}

/// A group too small to repay the build keeps the stock search.
#[test]
fn a_group_too_small_to_repay_the_build_keeps_the_stock_search() {
    let rules = shared_goal_rules();
    // A big map and two movers a few cells from the goal: the build would
    // visit the whole map for two short paths.
    let pass = shared_goal_pass(&rules, 128, &[(60, 60), (60, 62)], (64, 64));
    assert_eq!(pass.fields, 0, "the build did not repay itself");
    assert_eq!(pass.builds, 0, "no field was built");
    assert!(pass.steps > 0, "the pass expanded cells");
}

/// The batch's field cache changes no route: a field is used only while the
/// waiting registrations repay its build, so the same registrations route
/// the same way whether the batch holds a field or not, and a save and a
/// reload route the same way as the play before it.
#[test]
fn the_field_cache_changes_no_route() {
    let rules = shared_goal_rules();
    // A warm batch: eight registrations repayed the build, so the field was
    // built and held.
    let (mut warm_sim, movers) = shared_goal_scene(&rules, FAR_SIZE, &FAR_STARTS, FAR_GOAL);
    let first = run_pass(&mut warm_sim, &rules, &movers, &FAR_STARTS);
    assert_eq!(first.builds, 1, "the first pass built the field");
    assert_eq!(first.fields, 1, "the first pass used the field");
    assert_eq!(first.steps, 0, "the walk down the field expands no cells");
    // Two registrations no longer repay the build.
    let warm = run_pass(&mut warm_sim, &rules, &movers[..2], &FAR_STARTS[..2]);
    // A cold batch: the same two registrations, with no field built.
    let (mut cold_sim, cold_movers) = shared_goal_scene(&rules, FAR_SIZE, &FAR_STARTS, FAR_GOAL);
    let cold = run_pass(&mut cold_sim, &rules, &cold_movers[..2], &FAR_STARTS[..2]);
    assert_eq!(
        warm.steps, cold.steps,
        "the warm and the cold batch expand alike"
    );
    assert_eq!(
        warm.routes, cold.routes,
        "the warm and the cold batch route alike"
    );
}

/// A goal that stands on a deck takes no build slot: the field's plane is
/// the ground one, and a deck is not on it, so the group keeps the stock
/// search.
#[test]
fn a_bridge_goal_takes_no_build_slot() {
    let rules = shared_goal_rules();
    let (mut sim, movers) = shared_goal_scene(&rules, 64, &SHARED_GOAL_STARTS, SHARED_GOAL);
    let bounds = sim.playfield_bounds();
    let destination = DriveCoord {
        x: i32::from(SHARED_GOAL.0) * 256,
        y: i32::from(SHARED_GOAL.1) * 256,
        z: 0,
    };
    let requests: Vec<Option<FootPathRequest>> = movers
        .iter()
        .map(|id| FootPathRequest::track(&sim.substrate.entities, *id, destination, 0, bounds))
        .collect();
    // The goal cell holds a deck.
    let mut grid = (*sim.path_grid_snapshot().expect("the grid")).clone();
    grid.set_cell_for_test(SHARED_GOAL.0, SHARED_GOAL.1, 0, true, true);
    sim.batch_path_searches();
    // The demand of a real mass order: only the deck keeps the group from
    // repaying the build.
    let demand = BTreeMap::from([(goal_cell(destination), 4096u32)]);
    let (fields, counts) = sim.shared_goal_fields(&requests, &grid, &rules, &demand);
    assert_eq!(counts.built, 0, "no field was built for a goal on a deck");
    assert_eq!(counts.used, 0, "the group was served by no field");
    assert!(
        fields.iter().all(|field| field.is_none()),
        "no registration got a field"
    );
}

/// An infantryman keeps the stock search: he walks where a terrain object
/// stands, so the ground plane is not his plane.
#[test]
fn an_infantryman_keeps_the_stock_search() {
    let rules = shared_goal_rules();
    let (mut sim, movers) = shared_goal_scene(&rules, 64, &SHARED_GOAL_STARTS, SHARED_GOAL);
    // An infantryman joins the two tanks, all heading for the same cell.
    let infantry = spawn(&mut sim, &rules, "E1", (2, 10));
    send(&mut sim, &rules, infantry, SHARED_GOAL);
    let bounds = sim.playfield_bounds();
    let destination = DriveCoord {
        x: i32::from(SHARED_GOAL.0) * 256,
        y: i32::from(SHARED_GOAL.1) * 256,
        z: 0,
    };
    let requests: Vec<Option<FootPathRequest>> = movers
        .iter()
        .chain(std::iter::once(&infantry))
        .map(|id| FootPathRequest::track(&sim.substrate.entities, *id, destination, 0, bounds))
        .collect();
    let grid = sim.path_grid_snapshot().expect("the grid");
    sim.batch_path_searches();
    let demand = BTreeMap::from([(goal_cell(destination), 4096u32)]);
    let (fields, counts) = sim.shared_goal_fields(&requests, &grid, &rules, &demand);
    assert_eq!(counts.used, 1, "the tanks share one field");
    assert!(fields[0].is_some(), "the first tank gets the field");
    assert!(fields[1].is_some(), "the second tank gets the field");
    assert!(requests[2].is_some(), "the infantryman has a request");
    assert!(
        fields[2].is_none(),
        "the infantryman keeps the stock search"
    );
}

/// An infantryman is no demand: the field serves vehicles only, so his
/// registration does not count toward a build it would never repay.
#[test]
fn an_infantryman_is_no_demand() {
    let rules = shared_goal_rules();
    let (mut sim, movers) = shared_goal_scene(&rules, 64, &SHARED_GOAL_STARTS, SHARED_GOAL);
    // An infantryman heads for the same cell as a tank.
    let infantry = spawn(&mut sim, &rules, "E1", (2, 10));
    send(&mut sim, &rules, infantry, SHARED_GOAL);
    let pending = vec![
        (movers[0], WaitingRequest::NoQueue),
        (infantry, WaitingRequest::NoQueue),
    ];
    let demand = super::goal_demand(&sim.substrate.entities, &pending);
    assert_eq!(
        demand.get(&SHARED_GOAL).copied(),
        Some(1),
        "the infantryman is no demand"
    );
}

/// A Foot that waits twice is one demand: the batch answers one
/// registration a Foot, so the demand for a goal counts the Foot once.
#[test]
fn a_foot_that_waits_twice_is_one_demand() {
    let rules = shared_goal_rules();
    let (mut sim, movers) = shared_goal_scene(&rules, 64, &SHARED_GOAL_STARTS, SHARED_GOAL);
    let pending = vec![
        (movers[0], WaitingRequest::NoQueue),
        (movers[0], WaitingRequest::NoQueue),
        (movers[1], WaitingRequest::NoQueue),
    ];
    let demand = super::goal_demand(&sim.substrate.entities, &pending);
    assert_eq!(
        demand.get(&SHARED_GOAL).copied(),
        Some(2),
        "the foot that waits twice is one demand"
    );
}

/// The cache keeps its fields within its memory: a field holds a byte per
/// cell of the map it was built over, and the cache charges it that, not
/// the cells that reach the goal.
#[test]
fn the_field_cache_keeps_its_memory_within_the_cap() {
    let mut grid = crate::sim::pathfinding::PathGrid::test_all_passable(512, 512);
    // Only a corner of the map reaches the goal, so a field covers few
    // cells and still holds a byte for every cell of the map.
    for y in 0..512u16 {
        for x in 0..512u16 {
            if x < 16 || y < 16 {
                continue;
            }
            grid.set_blocked(x, y, true);
        }
    }
    let mut cache = super::GoalFieldCache::default();
    for goal in 0..40u16 {
        let field = std::sync::Arc::new(
            crate::sim::pathfinding::GoalField::build(&grid, (goal, 0)).expect("the field"),
        );
        cache.put((goal, 0), grid.revision(), field);
    }
    let held: usize = cache
        .fields
        .values()
        .map(|entry| entry.field.footprint())
        .sum();
    assert!(
        held <= super::GoalFieldCache::MAX_BYTES,
        "the cache holds {held} bytes"
    );
}
