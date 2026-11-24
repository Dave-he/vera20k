/
/
!
 
L
o
o
k
u
p
s
 
o
n
 
a
 
l
o
a
d
e
d
 
`
R
u
l
e
S
e
t
`
:
 
o
b
j
e
c
t
 
t
y
p
e
s
,
 
w
e
a
p
o
n
s
,
 
w
a
r
h
e
a
d
s
 
a
n
d
/
/
!
 
p
r
o
j
e
c
t
i
l
e
s
 
b
y
 
n
a
m
e
 
o
r
 
h
a
n
d
l
e
,
 
c
o
s
t
s
,
 
s
u
p
e
r
w
e
a
p
o
n
s
,
 
p
a
r
t
i
c
l
e
s
,
 
v
o
x
e
l
/
/
!
 
a
n
i
m
s
,
 
p
r
e
r
e
q
u
i
s
i
t
e
s
,
 
t
h
e
 
e
x
t
e
n
s
i
o
n
 
s
w
i
t
c
h
e
s
 
a
n
d
 
t
h
e
 
t
y
p
e
 
c
o
u
n
t
s
.
u
s
e
 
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
H
a
s
h
M
a
p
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
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
s
:
:
G
e
n
e
r
i
c
P
r
e
r
e
q
u
i
s
i
t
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
r
u
l
e
s
:
:
o
b
j
e
c
t
_
t
y
p
e
:
:
{
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
O
b
j
e
c
t
T
y
p
e
}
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
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
:
:
{
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
,
 
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
d
}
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
p
a
r
t
i
c
l
e
_
t
y
p
e
:
:
{
P
a
r
t
i
c
l
e
T
y
p
e
,
 
P
a
r
t
i
c
l
e
T
y
p
e
I
d
}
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
p
r
e
r
e
q
u
i
s
i
t
e
:
:
{
P
r
e
r
e
q
u
i
s
i
t
e
,
 
P
r
e
r
e
q
u
i
s
i
t
e
G
r
o
u
p
}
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
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
:
:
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
T
y
p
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
r
u
l
e
s
:
:
s
u
p
e
r
w
e
a
p
o
n
_
t
y
p
e
:
:
S
u
p
e
r
W
e
a
p
o
n
T
y
p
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
r
u
l
e
s
:
:
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
t
y
p
e
:
:
T
e
r
r
a
i
n
O
b
j
e
c
t
T
y
p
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
r
u
l
e
s
:
:
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
:
:
{
V
o
x
e
l
A
n
i
m
T
y
p
e
,
 
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
}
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
w
a
r
h
e
a
d
_
t
y
p
e
:
:
W
a
r
h
e
a
d
T
y
p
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
r
u
l
e
s
:
:
w
e
a
p
o
n
_
t
y
p
e
:
:
W
e
a
p
o
n
T
y
p
e
;
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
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
n
e
x
t
_
r
u
l
e
_
s
e
t
_
s
e
r
i
a
l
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
{
 
 
 
 
H
o
u
s
e
C
o
s
t
F
a
c
t
o
r
s
,
 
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
H
a
n
d
l
e
,
 
R
e
s
o
l
v
e
d
D
e
b
r
i
s
,
 
R
e
s
o
l
v
e
d
W
e
a
p
o
n
,
 
R
u
l
e
S
e
t
,
 
T
y
p
e
H
a
n
d
l
e
,
 
 
 
 
T
y
p
e
W
e
a
p
o
n
s
,
 
W
a
r
h
e
a
d
H
a
n
d
l
e
,
 
W
e
a
p
o
n
H
a
n
d
l
e
,
 
W
e
a
p
o
n
P
a
r
t
s
,
 
n
a
t
i
v
e
_
m
i
n
u
t
e
s
_
t
o
_
f
r
a
m
e
s
,
 
 
 
 
u
p
p
e
r
_
n
a
m
e
_
k
e
y
,
}
;
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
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
{
N
A
M
E
_
K
E
Y
_
C
O
P
I
E
S
,
 
T
Y
P
E
_
N
A
M
E
_
L
O
O
K
U
P
S
}
;
i
m
p
l
 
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
/
 
L
o
o
k
 
u
p
 
a
 
g
a
m
e
 
o
b
j
e
c
t
 
b
y
 
I
D
.
 
 
 
 
/
/
/
 
C
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
t
y
p
e
-
n
a
m
e
 
l
o
o
k
u
p
 
m
a
t
c
h
i
n
g
 
t
h
e
 
o
r
i
g
i
n
a
l
 
e
n
g
i
n
e
'
s
 
 
 
 
/
/
/
 
f
i
n
d
-
o
r
-
a
l
l
o
c
a
t
e
 
(
s
t
r
i
c
m
p
-
s
t
y
l
e
)
 
n
a
m
e
 
r
e
s
o
l
u
t
i
o
n
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
E
x
a
c
t
 
m
a
t
c
h
 
f
i
r
s
t
 
—
 
O
(
1
)
 
a
n
d
 
t
h
e
 
n
o
r
m
a
l
 
p
a
t
h
,
 
s
i
n
c
e
 
R
A
2
 
t
y
p
e
 
I
D
s
 
a
r
e
 
 
 
 
/
/
/
 
c
o
n
s
i
s
t
e
n
t
l
y
 
c
a
s
e
d
.
 
O
n
l
y
 
o
n
 
a
 
c
a
s
e
-
m
i
s
m
a
t
c
h
 
m
i
s
s
 
d
o
e
s
 
i
t
 
s
c
a
n
 
f
o
r
 
t
h
e
 
 
 
 
/
/
/
 
u
n
i
q
u
e
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
m
a
t
c
h
.
 
V
a
l
i
d
 
R
A
2
 
d
a
t
a
 
n
e
v
e
r
 
h
o
l
d
s
 
t
w
o
 
n
a
m
e
s
 
 
 
 
/
/
/
 
e
q
u
a
l
-
i
g
n
o
r
i
n
g
-
c
a
s
e
 
(
t
h
e
 
o
r
i
g
i
n
a
l
 
e
n
g
i
n
e
'
s
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
f
i
n
d
 
m
e
r
g
e
s
 
 
 
 
/
/
/
 
t
h
e
m
)
,
 
s
o
 
t
h
e
 
s
c
a
n
 
y
i
e
l
d
s
 
a
t
 
m
o
s
t
 
o
n
e
 
h
i
t
 
a
n
d
 
t
h
e
 
r
e
s
u
l
t
 
s
t
a
y
s
 
 
 
 
/
/
/
 
d
e
t
e
r
m
i
n
i
s
t
i
c
 
f
o
r
 
l
o
c
k
s
t
e
p
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
l
o
o
k
u
p
_
c
i
<
'
a
,
 
T
,
 
S
:
 
s
t
d
:
:
h
a
s
h
:
:
B
u
i
l
d
H
a
s
h
e
r
>
(
 
 
 
 
 
 
 
 
m
a
p
:
 
&
'
a
 
H
a
s
h
M
a
p
<
S
t
r
i
n
g
,
 
T
,
 
S
>
,
 
 
 
 
 
 
 
 
i
d
:
 
&
s
t
r
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
&
'
a
 
T
>
 
{
 
 
 
 
 
 
 
 
m
a
p
.
g
e
t
(
i
d
)
.
o
r
_
e
l
s
e
(
|
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
m
a
p
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
n
d
_
m
a
p
(
|
(
k
e
y
,
 
v
a
l
u
e
)
|
 
k
e
y
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
i
d
)
.
t
h
e
n
_
s
o
m
e
(
v
a
l
u
e
)
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
C
4
 
c
h
a
r
g
e
'
s
 
f
u
s
e
,
 
`
f
t
o
l
(
C
4
D
e
l
a
y
 
*
 
9
0
0
.
0
)
`
,
 
w
h
i
c
h
 
t
h
e
 
p
l
a
n
t
 
s
t
a
r
t
s
 
 
 
 
/
/
/
 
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
'
s
 
C
4
T
i
m
e
r
 
w
i
t
h
 
(
`
I
n
f
a
n
t
r
y
C
l
a
s
s
:
:
P
e
r
_
C
e
l
l
_
P
r
o
c
e
s
s
 
 
 
 
/
/
/
 
0
x
0
0
5
1
A
5
E
2
.
.
0
x
0
0
5
1
A
6
0
8
`
)
.
 
U
n
d
e
r
 
t
h
e
 
p
r
o
c
e
s
s
'
s
 
c
h
o
p
 
c
o
n
t
r
o
l
 
w
o
r
d
 
r
e
t
a
i
l
 
 
 
 
/
/
/
 
`
.
0
3
`
,
 
s
c
a
n
n
e
d
 
t
h
r
o
u
g
h
 
`
f
l
o
a
t
`
,
 
g
i
v
e
s
 
2
6
.
 
 
 
 
p
u
b
 
f
n
 
c
4
_
d
e
l
a
y
_
f
r
a
m
e
s
(
&
s
e
l
f
)
 
-
>
 
i
3
2
 
{
 
 
 
 
 
 
 
 
n
a
t
i
v
e
_
m
i
n
u
t
e
s
_
t
o
_
f
r
a
m
e
s
(
s
e
l
f
.
c
4
_
d
e
l
a
y
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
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
'
s
 
f
l
a
s
h
 
a
t
 
a
 
C
4
 
p
l
a
n
t
,
 
`
f
t
o
l
(
C
4
D
e
l
a
y
 
*
 
9
0
0
.
0
 
*
 
0
.
5
)
`
 
 
 
 
/
/
/
 
(
`
0
x
0
0
5
1
A
5
B
6
.
.
0
x
0
0
5
1
A
5
D
0
`
)
:
 
t
h
e
 
9
0
0
.
0
 
p
r
o
d
u
c
t
 
s
t
a
y
s
 
o
n
 
t
h
e
 
x
8
7
 
s
t
a
c
k
 
 
 
 
/
/
/
 
f
o
r
 
t
h
e
 
h
a
l
v
i
n
g
.
 
R
e
t
a
i
l
 
g
i
v
e
s
 
1
3
.
 
 
 
 
p
u
b
 
f
n
 
c
4
_
f
l
a
s
h
_
f
r
a
m
e
s
(
&
s
e
l
f
)
 
-
>
 
i
3
2
 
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
u
t
i
l
:
:
n
a
t
i
v
e
_
x
8
7
:
:
{
M
a
s
k
e
d
X
8
7
C
h
o
p
5
3
 
a
s
 
X
8
7
,
 
N
a
t
i
v
e
F
6
4
B
i
t
s
}
;
 
 
 
 
 
 
 
 
X
8
7
:
:
f
t
o
l
_
i
3
2
_
l
o
w
_
m
a
s
k
e
d
(
X
8
7
:
:
m
u
l
(
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
:
:
m
u
l
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
:
:
l
o
a
d
_
f
6
4
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
f
r
o
m
_
b
i
t
s
(
s
e
l
f
.
c
4
_
d
e
l
a
y
.
t
o
_
b
i
t
s
(
)
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
:
:
l
o
a
d
_
i
3
2
(
9
0
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
)
,
 
 
 
 
 
 
 
 
 
 
 
 
X
8
7
:
:
l
o
a
d
_
f
6
4
(
N
a
t
i
v
e
F
6
4
B
i
t
s
:
:
H
A
L
F
)
,
 
 
 
 
 
 
 
 
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
e
s
t
 
b
u
i
l
d
s
 
o
n
l
y
:
 
h
o
w
 
m
a
n
y
 
t
i
m
e
s
 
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
 
h
a
s
 
l
o
o
k
e
d
 
a
 
t
y
p
e
'
s
 
 
 
 
/
/
/
 
r
e
c
o
r
d
 
u
p
 
b
y
 
n
a
m
e
 
(
[
`
S
e
l
f
:
:
o
b
j
e
c
t
`
]
)
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
t
y
p
e
_
n
a
m
e
_
l
o
o
k
u
p
s
(
)
 
-
>
 
u
6
4
 
{
 
 
 
 
 
 
 
 
T
Y
P
E
_
N
A
M
E
_
L
O
O
K
U
P
S
.
w
i
t
h
(
s
t
d
:
:
c
e
l
l
:
:
C
e
l
l
:
:
g
e
t
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
e
s
t
 
b
u
i
l
d
s
 
o
n
l
y
:
 
h
o
w
 
m
a
n
y
 
u
p
p
e
r
c
a
s
e
 
c
o
p
i
e
s
 
o
f
 
a
 
t
y
p
e
 
n
a
m
e
 
t
h
i
s
 
 
 
 
/
/
/
 
t
h
r
e
a
d
 
h
a
s
 
m
a
d
e
 
t
o
 
l
o
o
k
 
o
n
e
 
u
p
 
(
[
`
u
p
p
e
r
_
n
a
m
e
_
k
e
y
`
]
)
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
n
a
m
e
_
k
e
y
_
c
o
p
i
e
s
(
)
 
-
>
 
u
6
4
 
{
 
 
 
 
 
 
 
 
N
A
M
E
_
K
E
Y
_
C
O
P
I
E
S
.
w
i
t
h
(
s
t
d
:
:
c
e
l
l
:
:
C
e
l
l
:
:
g
e
t
)
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
a
 
t
y
p
e
 
n
a
m
e
 
t
o
 
i
t
s
 
h
a
n
d
l
e
,
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
l
y
 
(
e
n
g
i
n
e
 
p
a
r
i
t
y
)
.
 
 
 
 
p
u
b
 
f
n
 
t
y
p
e
_
h
a
n
d
l
e
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
T
y
p
e
H
a
n
d
l
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
o
b
j
e
c
t
_
i
n
d
e
x
.
g
e
t
(
&
*
u
p
p
e
r
_
n
a
m
e
_
k
e
y
(
i
d
)
)
.
c
o
p
i
e
d
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
A
c
t
i
o
n
1
0
6
'
s
 
a
c
t
i
v
e
6
D
F
5
D
1
 
a
n
d
 
F
l
a
s
h
C
a
m
e
o
1
1
5
'
s
6
E
4
1
5
0
 
c
o
m
p
a
r
e
 
I
D
s
 
w
i
t
h
 
e
x
a
c
t
 
c
a
s
e
,
 
 
 
 
/
/
/
 
s
c
a
n
n
i
n
g
 
T
e
c
h
n
o
T
y
p
e
:
:
A
r
r
a
y
 
A
8
E
B
0
4
/
c
o
u
n
t
A
8
E
B
1
0
 
b
a
c
k
w
a
r
d
s
.
 
T
h
i
s
 
h
a
s
 
 
 
 
/
/
/
 
d
i
f
f
e
r
e
n
t
 
s
e
m
a
n
t
i
c
s
 
f
r
o
m
 
b
r
o
a
d
 
`
o
b
j
e
c
t
(
)
`
 
a
n
d
 
s
u
b
t
y
p
e
 
l
o
o
k
u
p
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
T
h
e
 
o
l
d
 
O
b
j
e
c
t
T
y
p
e
 
p
r
o
j
e
c
t
i
o
n
 
m
e
r
g
e
s
 
r
e
p
e
a
t
e
d
 
I
D
s
 
i
n
 
o
n
e
 
c
a
t
e
g
o
r
y
.
 
 
 
 
/
/
/
 
N
a
t
i
v
e
 
c
a
n
 
c
o
n
s
t
r
u
c
t
 
t
h
o
s
e
 
f
r
o
m
 
>
2
4
-
b
y
t
e
 
f
a
c
t
o
r
y
 
i
n
p
u
t
s
.
 
I
f
 
t
h
e
 
l
a
s
t
 
 
 
 
/
/
/
 
n
a
t
i
v
e
 
m
a
t
c
h
 
i
s
 
o
n
e
 
o
f
 
t
h
e
s
e
 
u
n
r
e
p
r
e
s
e
n
t
a
b
l
e
 
i
d
e
n
t
i
t
i
e
s
,
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
/
/
/
 
n
e
v
e
r
 
r
e
d
i
r
e
c
t
 
t
h
e
 
m
u
t
a
t
i
o
n
 
t
o
 
a
n
 
e
a
r
l
i
e
r
/
g
l
o
b
a
l
 
b
r
o
a
d
-
l
o
o
k
u
p
 
w
i
n
n
e
r
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
n
a
t
i
v
e
_
t
e
c
h
n
o
_
t
y
p
e
_
e
x
a
c
t
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
O
b
j
e
c
t
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
n
a
t
i
v
e
_
t
e
c
h
n
o
_
t
y
p
e
_
o
r
d
e
r
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
r
e
v
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
n
d
(
|
(
_
,
 
s
t
o
r
e
d
_
i
d
,
 
_
)
|
 
s
t
o
r
e
d
_
i
d
 
=
=
 
i
d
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
(
_
,
 
_
,
 
h
a
n
d
l
e
)
|
 
*
h
a
n
d
l
e
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
a
n
d
l
e
|
 
s
e
l
f
.
o
b
j
e
c
t
_
b
y
_
h
a
n
d
l
e
(
h
a
n
d
l
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
A
r
e
s
 
3
.
0
 
T
e
c
h
n
o
T
y
p
e
C
l
a
s
s
:
:
F
i
n
d
 
(
A
r
e
s
.
d
l
l
 
1
0
0
0
7
E
A
0
)
:
 
u
n
l
e
s
s
 
t
h
e
 
n
a
m
e
 
i
s
 
 
 
 
/
/
/
 
`
n
o
n
e
`
 
o
r
 
`
<
n
o
n
e
>
`
 
(
C
C
I
N
I
C
l
a
s
s
:
:
I
s
B
l
a
n
k
 
1
0
0
0
3
9
5
0
)
,
 
t
h
e
 
f
i
r
s
t
 
t
y
p
e
 
o
f
 
 
 
 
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
 
T
e
c
h
n
o
T
y
p
e
 
a
r
r
a
y
 
w
h
o
s
e
 
I
D
 
m
a
t
c
h
e
s
 
i
g
n
o
r
i
n
g
 
A
S
C
I
I
 
c
a
s
e
 
 
 
 
/
/
/
 
(
`
s
t
r
c
m
p
i
`
)
.
 
A
n
 
u
n
r
e
p
r
e
s
e
n
t
a
b
l
e
 
f
i
r
s
t
 
m
a
t
c
h
 
a
n
s
w
e
r
s
 
N
o
n
e
,
 
a
s
 
a
b
o
v
e
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
a
r
e
s
_
f
i
n
d
_
t
e
c
h
n
o
_
t
y
p
e
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
O
b
j
e
c
t
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
i
f
 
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
i
s
_
n
a
t
i
v
e
_
n
o
n
e
_
t
y
p
e
_
n
a
m
e
(
i
d
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
 
s
l
o
t
 
o
f
 
t
h
e
 
I
D
,
 
i
n
d
e
x
e
d
 
o
n
c
e
:
 
t
r
i
g
g
e
r
 
e
v
e
n
t
s
 
a
s
k
 
t
h
i
s
 
 
 
 
 
 
 
 
/
/
 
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
 
(
V
E
R
A
-
o
n
l
y
;
 
t
h
e
 
s
a
m
e
 
a
n
s
w
e
r
 
a
s
 
t
h
e
 
s
c
a
n
)
.
 
 
 
 
 
 
 
 
s
e
l
f
.
a
r
e
s
_
t
e
c
h
n
o
_
t
y
p
e
_
f
i
r
s
t
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
&
*
u
p
p
e
r
_
n
a
m
e
_
k
e
y
(
i
d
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
&
s
l
o
t
|
 
s
e
l
f
.
n
a
t
i
v
e
_
t
e
c
h
n
o
_
t
y
p
e
_
o
r
d
e
r
[
s
l
o
t
]
.
2
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
a
n
d
l
e
|
 
s
e
l
f
.
o
b
j
e
c
t
_
b
y
_
h
a
n
d
l
e
(
h
a
n
d
l
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
i
s
 
s
e
t
'
s
 
i
d
e
n
t
i
t
y
:
 
n
o
n
z
e
r
o
 
a
n
d
 
d
i
s
t
i
n
c
t
 
f
r
o
m
 
e
v
e
r
y
 
o
t
h
e
r
 
`
R
u
l
e
S
e
t
`
 
 
 
 
/
/
/
 
b
u
i
l
t
 
i
n
 
t
h
e
 
p
r
o
c
e
s
s
.
 
I
t
 
r
e
a
c
h
e
s
 
n
o
 
r
e
s
u
l
t
;
 
c
a
c
h
e
s
 
o
f
 
h
a
n
d
l
e
s
 
c
o
m
p
a
r
e
 
 
 
 
/
/
/
 
i
t
 
t
o
 
k
n
o
w
 
w
h
o
s
e
 
h
a
n
d
l
e
s
 
t
h
e
y
 
h
o
l
d
.
 
 
 
 
p
u
b
 
f
n
 
s
e
r
i
a
l
(
&
s
e
l
f
)
 
-
>
 
u
6
4
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
s
e
r
i
a
l
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
i
s
 
s
e
t
 
a
s
 
a
 
d
i
s
t
i
n
c
t
 
s
e
t
:
 
a
 
t
e
s
t
'
s
 
c
o
p
y
 
o
f
 
a
 
s
h
a
r
e
d
 
r
e
t
a
i
l
 
l
o
a
d
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
w
i
t
h
_
f
r
e
s
h
_
s
e
r
i
a
l
(
m
u
t
 
s
e
l
f
)
 
-
>
 
S
e
l
f
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
s
e
r
i
a
l
 
=
 
n
e
x
t
_
r
u
l
e
_
s
e
t
_
s
e
r
i
a
l
(
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
s
o
l
v
e
_
h
a
n
d
l
e
s
(
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
b
u
i
l
d
_
s
o
u
n
d
_
n
a
m
e
s
(
)
;
 
 
 
 
 
 
 
 
s
e
l
f
 
 
 
 
}
 
 
 
 
/
/
/
 
D
e
r
e
f
e
r
e
n
c
e
 
a
 
h
a
n
d
l
e
 
t
o
 
i
t
s
 
o
b
j
e
c
t
.
 
H
a
n
d
l
e
s
 
o
n
l
y
 
o
r
i
g
i
n
a
t
e
 
f
r
o
m
 
t
h
i
s
 
 
 
 
/
/
/
 
`
R
u
l
e
S
e
t
`
,
 
s
o
 
t
h
e
 
i
n
d
e
x
 
i
s
 
a
l
w
a
y
s
 
i
n
 
b
o
u
n
d
s
.
 
 
 
 
#
[
i
n
l
i
n
e
]
 
 
 
 
p
u
b
 
f
n
 
o
b
j
e
c
t
_
b
y
_
h
a
n
d
l
e
(
&
s
e
l
f
,
 
h
a
n
d
l
e
:
 
T
y
p
e
H
a
n
d
l
e
)
 
-
>
 
&
O
b
j
e
c
t
T
y
p
e
 
{
 
 
 
 
 
 
 
 
&
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
 
 
 
 
}
 
 
 
 
/
/
/
 
L
o
o
k
 
u
p
 
a
 
g
a
m
e
 
o
b
j
e
c
t
 
b
y
 
I
D
 
(
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
,
 
e
n
g
i
n
e
 
p
a
r
i
t
y
)
.
 
 
 
 
p
u
b
 
f
n
 
o
b
j
e
c
t
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
O
b
j
e
c
t
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
 
 
 
 
T
Y
P
E
_
N
A
M
E
_
L
O
O
K
U
P
S
.
w
i
t
h
(
|
c
o
u
n
t
|
 
c
o
u
n
t
.
s
e
t
(
c
o
u
n
t
.
g
e
t
(
)
 
+
 
1
)
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
t
y
p
e
_
h
a
n
d
l
e
(
i
d
)
.
m
a
p
(
|
h
|
 
s
e
l
f
.
o
b
j
e
c
t
_
b
y
_
h
a
n
d
l
e
(
h
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
C
a
m
e
o
1
0
0
3
4
E
7
5
/
1
0
0
3
4
F
3
F
 
a
n
d
 
S
P
E
C
I
A
L
_
P
L
A
C
E
1
0
0
3
8
E
B
9
 
u
s
e
 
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
 
r
e
t
a
i
n
e
d
 
f
l
a
g
.
 
E
x
p
o
s
e
 
t
h
e
 
f
a
c
t
 
w
i
t
h
o
u
t
 
e
x
p
o
r
t
i
n
g
 
m
u
t
a
b
l
e
 
S
W
E
x
t
 
s
t
a
t
e
.
 
 
 
 
p
u
b
 
f
n
 
s
u
p
e
r
_
w
e
a
p
o
n
_
u
s
e
s
_
a
i
_
t
a
r
g
e
t
i
n
g
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
a
r
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
s
u
p
e
r
_
w
e
a
p
o
n
_
t
a
r
g
e
t
_
p
o
l
i
c
y
(
i
d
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
p
o
l
i
c
y
|
 
p
o
l
i
c
y
.
u
s
e
_
a
i
_
t
a
r
g
e
t
i
n
g
(
)
)
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
f
a
l
s
e
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
o
r
d
e
r
e
d
 
S
W
T
y
p
e
E
x
t
 
t
a
r
g
e
t
i
n
g
 
f
i
e
l
d
s
 
o
f
 
a
n
 
A
r
e
s
 
G
e
n
e
r
i
c
W
a
r
h
e
a
d
 
o
r
 
 
 
 
/
/
/
 
U
n
i
t
D
e
l
i
v
e
r
y
 
t
y
p
e
.
 
S
t
o
c
k
 
t
y
p
e
s
 
k
e
e
p
 
t
h
e
i
r
 
r
e
t
a
i
l
 
d
i
s
p
a
t
c
h
 
o
w
n
e
r
s
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
s
u
p
e
r
_
w
e
a
p
o
n
_
t
a
r
g
e
t
_
p
o
l
i
c
y
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
i
d
:
 
&
s
t
r
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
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
s
u
p
e
r
w
e
a
p
o
n
_
t
a
r
g
e
t
i
n
g
:
:
A
r
e
s
S
u
p
e
r
W
e
a
p
o
n
T
a
r
g
e
t
i
n
g
S
t
a
t
e
>
 
{
 
 
 
 
 
 
 
 
i
f
 
!
s
e
l
f
.
s
u
p
e
r
_
w
e
a
p
o
n
(
i
d
)
?
.
k
i
n
d
.
h
a
s
_
a
r
e
s
_
h
a
n
d
l
e
r
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
s
u
p
e
r
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
(
i
d
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
m
e
t
a
d
a
t
a
|
 
m
e
t
a
d
a
t
a
.
t
a
r
g
e
t
i
n
g
(
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
`
T
y
p
e
 
=
=
 
R
u
l
e
s
+
0
x
4
9
8
`
 
(
`
[
G
e
n
e
r
a
l
]
 
P
r
i
s
m
T
y
p
e
=
`
,
 
`
0
x
0
0
4
4
B
2
F
8
`
)
.
 
A
r
e
s
 
 
 
 
/
/
/
 
a
s
k
s
 
t
h
e
 
t
y
p
e
'
s
 
`
P
r
i
s
m
F
o
r
w
a
r
d
i
n
g
=
`
 
i
n
s
t
e
a
d
 
(
`
r
u
l
e
s
:
:
a
r
e
s
_
p
r
i
s
m
_
f
o
r
w
a
r
d
i
n
g
`
)
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
i
s
_
p
r
i
s
m
_
t
y
p
e
(
&
s
e
l
f
,
 
o
b
j
e
c
t
:
 
&
O
b
j
e
c
t
T
y
p
e
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
g
e
n
e
r
a
l
 
 
 
 
 
 
 
 
 
 
 
 
.
p
r
i
s
m
_
t
y
p
e
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
d
e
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
p
r
i
s
m
_
t
y
p
e
|
 
o
b
j
e
c
t
.
i
d
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
p
r
i
s
m
_
t
y
p
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
R
o
c
k
e
t
S
t
r
u
c
t
 
a
 
R
o
c
k
e
t
 
o
w
n
e
r
 
o
f
 
t
h
i
s
 
t
y
p
e
 
f
l
i
e
s
 
b
y
 
a
n
d
 
w
h
e
t
h
e
r
 
i
t
s
 
 
 
 
/
/
/
 
T
y
p
e
 
i
s
 
t
h
e
 
C
M
i
s
l
 
t
y
p
e
 
(
[
`
M
i
s
s
i
l
e
S
p
a
w
n
R
u
l
e
s
:
:
r
o
c
k
e
t
_
b
l
o
c
k
`
]
)
.
 
A
 
g
a
m
e
 
 
 
 
/
/
/
 
A
r
e
s
 
p
l
a
y
s
 
i
n
 
t
a
k
e
s
 
a
 
`
M
i
s
s
i
l
e
.
C
u
s
t
o
m
`
 
A
i
r
c
r
a
f
t
T
y
p
e
'
s
 
o
w
n
 
b
l
o
c
k
 
f
i
r
s
t
:
 
 
 
 
/
/
/
 
h
o
o
k
s
 
0
x
6
6
2
2
E
0
 
(
A
r
e
s
.
d
l
l
 
1
0
0
6
1
0
F
0
)
,
 
0
x
6
6
3
0
5
A
 
(
1
0
0
6
0
F
A
0
)
,
 
0
x
6
6
3
2
F
2
 
 
 
 
/
/
/
 
(
1
0
0
6
1
0
C
0
)
 
a
n
d
 
0
x
6
6
3
4
F
6
 
(
1
0
0
6
1
0
9
0
)
.
 
T
h
a
t
 
b
l
o
c
k
'
s
 
T
y
p
e
 
i
s
 
t
h
e
 
t
y
p
e
 
 
 
 
/
/
/
 
i
t
s
e
l
f
,
 
w
h
i
c
h
 
P
r
o
c
e
s
s
'
s
 
B
o
o
m
e
r
 
a
r
m
s
 
c
o
m
p
a
r
e
 
w
i
t
h
 
C
M
i
s
l
T
y
p
e
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
[
`
M
i
s
s
i
l
e
S
p
a
w
n
R
u
l
e
s
:
:
r
o
c
k
e
t
_
b
l
o
c
k
`
]
:
 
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
m
i
s
s
i
l
e
_
s
p
a
w
n
:
:
M
i
s
s
i
l
e
S
p
a
w
n
R
u
l
e
s
:
:
r
o
c
k
e
t
_
b
l
o
c
k
 
 
 
 
p
u
b
 
f
n
 
r
o
c
k
e
t
_
b
l
o
c
k
(
 
 
 
 
 
 
 
 
&
s
e
l
f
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
 
 
 
 
)
 
-
>
 
(
&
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
m
i
s
s
i
l
e
_
s
p
a
w
n
:
:
M
i
s
s
i
l
e
S
p
a
w
n
P
a
r
a
m
s
,
 
b
o
o
l
)
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
a
r
e
s
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
l
e
t
 
S
o
m
e
(
b
l
o
c
k
)
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
r
e
s
_
m
i
s
s
i
l
e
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
m
i
s
s
i
l
e
|
 
m
i
s
s
i
l
e
.
c
u
s
t
o
m
_
b
l
o
c
k
(
)
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
c
m
i
s
l
 
=
 
b
l
o
c
k
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
y
p
e
_
n
a
m
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
&
s
e
l
f
.
m
i
s
s
i
l
e
_
s
p
a
w
n
.
c
m
i
s
l
.
t
y
p
e
_
n
a
m
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
(
b
l
o
c
k
,
 
c
m
i
s
l
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
m
i
s
s
i
l
e
_
s
p
a
w
n
.
r
o
c
k
e
t
_
b
l
o
c
k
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
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
p
u
f
f
s
 
a
n
d
 
i
m
p
a
c
t
 
w
e
a
p
o
n
 
o
f
 
a
 
R
o
c
k
e
t
 
o
w
n
e
r
 
o
f
 
t
h
i
s
 
t
y
p
e
.
 
A
r
e
s
 
 
 
 
/
/
/
 
r
e
a
d
s
 
t
h
e
m
 
f
o
r
 
e
v
e
r
y
 
A
i
r
c
r
a
f
t
T
y
p
e
 
(
`
M
i
s
s
i
l
e
.
T
a
k
e
O
f
f
A
n
i
m
`
,
 
 
 
 
/
/
/
 
`
M
i
s
s
i
l
e
.
T
r
a
i
l
e
r
A
n
i
m
`
,
 
`
M
i
s
s
i
l
e
.
T
r
a
i
l
e
r
S
e
p
a
r
a
t
i
o
n
`
,
 
h
o
o
k
s
 
0
x
6
6
2
3
8
A
,
 
 
 
 
/
/
/
 
0
x
6
6
2
5
1
2
,
 
0
x
6
6
2
7
E
5
 
a
n
d
 
0
x
6
6
2
D
8
5
;
 
t
h
e
 
w
e
a
p
o
n
s
 
o
n
l
y
 
f
o
r
 
 
 
 
/
/
/
 
`
M
i
s
s
i
l
e
.
C
u
s
t
o
m
`
,
 
0
x
6
6
3
2
1
8
)
.
 
 
 
 
p
u
b
 
f
n
 
r
o
c
k
e
t
_
t
y
p
e
_
e
x
t
(
 
 
 
 
 
 
 
 
&
s
e
l
f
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
 
 
 
 
)
 
-
>
 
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
m
i
s
s
i
l
e
_
s
p
a
w
n
:
:
R
o
c
k
e
t
T
y
p
e
E
x
t
<
'
_
>
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
a
r
e
s
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
l
e
t
 
S
o
m
e
(
m
i
s
s
i
l
e
)
 
=
 
s
e
l
f
.
a
r
e
s
_
m
i
s
s
i
l
e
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
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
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
m
i
s
s
i
l
e
_
s
p
a
w
n
:
:
R
o
c
k
e
t
T
y
p
e
E
x
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
a
k
e
o
f
f
_
a
n
i
m
:
 
m
i
s
s
i
l
e
.
t
a
k
e
o
f
f
_
a
n
i
m
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
r
a
i
l
e
r
_
a
n
i
m
:
 
m
i
s
s
i
l
e
.
t
r
a
i
l
e
r
_
a
n
i
m
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
t
r
a
i
l
e
r
_
s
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
 
m
i
s
s
i
l
e
.
t
r
a
i
l
e
r
_
s
e
p
a
r
a
t
i
o
n
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
s
:
 
[
m
i
s
s
i
l
e
.
w
e
a
p
o
n
(
f
a
l
s
e
)
,
 
m
i
s
s
i
l
e
.
w
e
a
p
o
n
(
t
r
u
e
)
]
,
 
 
 
 
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
m
i
s
s
i
l
e
_
s
p
a
w
n
:
:
R
o
c
k
e
t
T
y
p
e
E
x
t
:
:
S
T
O
C
K
 
 
 
 
}
 
 
 
 
/
/
/
 
F
r
a
m
e
s
 
a
 
l
a
u
n
c
h
e
d
 
m
i
s
s
i
l
e
 
n
o
d
e
 
o
f
 
a
 
`
S
p
a
w
n
s
=
`
 
p
o
o
l
 
o
f
 
t
h
i
s
 
t
y
p
e
 
w
a
i
t
s
 
 
 
 
/
/
/
 
b
e
f
o
r
e
 
i
t
 
e
x
p
i
r
e
s
 
i
t
s
 
c
h
i
l
d
,
 
o
r
 
`
N
o
n
e
`
 
w
h
e
n
 
t
h
e
 
p
o
o
l
'
s
 
n
o
d
e
s
 
a
r
e
 
n
o
t
 
 
 
 
/
/
/
 
m
i
s
s
i
l
e
s
.
 
T
h
e
 
n
o
d
e
 
f
l
a
g
 
i
s
 
s
e
t
 
f
o
r
 
t
h
e
 
t
h
r
e
e
 
R
u
l
e
s
 
f
a
m
i
l
i
e
s
 
 
 
 
/
/
/
 
(
`
0
x
0
0
6
B
6
D
6
0
`
,
 
`
0
x
0
0
6
B
7
8
F
8
`
)
 
a
n
d
 
t
h
e
 
w
a
i
t
 
r
e
a
d
s
 
t
h
e
i
r
 
f
r
a
m
e
s
 
 
 
 
/
/
/
 
(
`
0
x
0
0
6
B
7
A
7
2
`
)
;
 
A
r
e
s
 
a
d
d
s
 
a
 
`
M
i
s
s
i
l
e
.
C
u
s
t
o
m
`
 
t
y
p
e
 
w
i
t
h
 
i
t
s
 
o
w
n
 
 
 
 
/
/
/
 
P
a
u
s
e
F
r
a
m
e
s
 
+
 
T
i
l
t
F
r
a
m
e
s
 
(
S
p
a
w
n
M
a
n
a
g
e
r
C
l
a
s
s
_
C
T
O
R
_
C
u
s
t
o
m
M
i
s
s
i
l
e
 
 
 
 
/
/
/
 
1
0
0
6
1
3
2
0
,
 
U
p
d
a
t
e
_
C
u
s
t
o
m
M
i
s
s
i
l
e
 
1
0
0
6
1
3
A
0
,
 
U
p
d
a
t
e
_
C
u
s
t
o
m
M
i
s
s
i
l
e
2
 
 
 
 
/
/
/
 
1
0
0
6
1
3
C
0
)
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
s
p
a
w
n
_
m
i
s
s
i
l
e
_
w
a
i
t
_
f
r
a
m
e
s
(
&
s
e
l
f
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
)
 
-
>
 
O
p
t
i
o
n
<
u
3
2
>
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
a
r
e
s
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
l
e
t
 
S
o
m
e
(
b
l
o
c
k
)
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
r
e
s
_
m
i
s
s
i
l
e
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
m
i
s
s
i
l
e
|
 
m
i
s
s
i
l
e
.
c
u
s
t
o
m
_
b
l
o
c
k
(
)
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
S
o
m
e
(
b
l
o
c
k
.
t
i
l
t
_
f
r
a
m
e
s
.
w
r
a
p
p
i
n
g
_
a
d
d
(
b
l
o
c
k
.
p
a
u
s
e
_
f
r
a
m
e
s
)
.
m
a
x
(
0
)
 
a
s
 
u
3
2
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
m
i
s
s
i
l
e
_
s
p
a
w
n
 
 
 
 
 
 
 
 
 
 
 
 
.
f
a
m
i
l
y
_
o
f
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
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
f
a
m
i
l
y
|
 
s
e
l
f
.
m
i
s
s
i
l
e
_
s
p
a
w
n
.
k
a
m
i
k
a
z
e
_
w
a
i
t
_
f
r
a
m
e
s
(
f
a
m
i
l
y
)
)
 
 
 
 
}
 
 
 
 
f
n
 
a
r
e
s
_
m
i
s
s
i
l
e
(
 
 
 
 
 
 
 
 
&
s
e
l
f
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
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
&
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
a
r
e
s
_
t
e
c
h
n
o
_
t
y
p
e
:
:
C
u
s
t
o
m
M
i
s
s
i
l
e
R
u
l
e
s
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
o
b
j
e
c
t
_
i
n
_
c
a
t
e
g
o
r
y
(
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
A
i
r
c
r
a
f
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
)
?
 
 
 
 
 
 
 
 
 
 
 
 
.
t
e
c
h
n
o
_
c
o
m
b
a
t
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
i
s
s
i
l
e
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
o
n
e
 
n
a
m
e
 
w
i
t
h
i
n
 
a
 
s
p
e
c
i
f
i
c
 
n
a
t
i
v
e
 
T
e
c
h
n
o
T
y
p
e
 
r
e
g
i
s
t
r
y
.
 
 
 
 
/
/
/
 
C
a
t
e
g
o
r
y
 
p
l
u
s
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
I
D
 
i
s
 
t
h
e
 
s
t
a
b
l
e
 
a
n
a
l
o
g
u
e
 
o
f
 
t
h
e
 
 
 
 
/
/
/
 
c
a
t
e
g
o
r
y
-
d
i
s
t
i
n
c
t
 
p
o
i
n
t
e
r
 
r
e
t
a
i
n
e
d
 
b
y
 
n
a
t
i
v
e
 
T
a
s
k
F
o
r
c
e
 
e
n
t
r
i
e
s
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
o
b
j
e
c
t
_
i
n
_
c
a
t
e
g
o
r
y
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
 
 
 
 
 
 
 
i
d
:
 
&
s
t
r
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
&
O
b
j
e
c
t
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
t
y
p
e
_
h
a
n
d
l
e
_
i
n
_
c
a
t
e
g
o
r
y
(
c
a
t
e
g
o
r
y
,
 
i
d
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
a
n
d
l
e
|
 
s
e
l
f
.
o
b
j
e
c
t
_
b
y
_
h
a
n
d
l
e
(
h
a
n
d
l
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
h
a
n
d
l
e
 
o
f
 
t
h
e
 
o
b
j
e
c
t
 
[
`
S
e
l
f
:
:
o
b
j
e
c
t
_
i
n
_
c
a
t
e
g
o
r
y
`
]
 
a
n
s
w
e
r
s
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
t
y
p
e
_
h
a
n
d
l
e
_
i
n
_
c
a
t
e
g
o
r
y
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
 
 
 
 
 
 
 
i
d
:
 
&
s
t
r
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
T
y
p
e
H
a
n
d
l
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
i
d
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
c
o
m
p
u
t
e
r
'
s
 
b
a
s
e
 
d
e
f
e
n
s
e
 
c
a
n
d
i
d
a
t
e
s
 
o
f
 
a
 
H
o
u
s
e
'
s
 
s
i
d
e
 
 
 
 
/
/
/
 
(
`
H
o
u
s
e
T
y
p
e
C
l
a
s
s
+
0
x
B
C
`
)
:
 
A
l
l
i
e
d
 
f
o
r
 
s
i
d
e
 
0
,
 
S
o
v
i
e
t
 
f
o
r
 
1
,
 
T
h
i
r
d
 
f
o
r
 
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
 
(
`
0
x
0
0
5
0
7
B
C
A
.
.
0
x
0
0
5
0
7
B
F
A
`
)
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
b
a
s
e
_
d
e
f
e
n
s
e
_
t
y
p
e
s
(
&
s
e
l
f
,
 
s
i
d
e
_
i
n
d
e
x
:
 
i
3
2
)
 
-
>
 
&
[
S
t
r
i
n
g
]
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
a
r
e
s
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
l
e
t
 
S
o
m
e
(
t
y
p
e
s
)
 
=
 
s
e
l
f
.
s
i
d
e
_
b
a
s
e
_
d
e
f
e
n
s
e
s
(
s
i
d
e
_
i
n
d
e
x
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
t
y
p
e
s
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
m
a
t
c
h
 
s
i
d
e
_
i
n
d
e
x
 
{
 
 
 
 
 
 
 
 
 
 
 
 
0
 
=
>
 
&
s
e
l
f
.
a
l
l
i
e
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
1
 
=
>
 
&
s
e
l
f
.
s
o
v
i
e
t
_
b
a
s
e
_
d
e
f
e
n
s
e
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
_
 
=
>
 
&
s
e
l
f
.
t
h
i
r
d
_
b
a
s
e
_
d
e
f
e
n
s
e
_
t
y
p
e
s
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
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
 
a
t
 
n
a
t
i
v
e
 
a
r
r
a
y
 
i
n
d
e
x
 
`
i
n
d
e
x
`
 
(
`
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
[
i
n
d
e
x
]
`
,
 
 
 
 
/
/
/
 
t
h
e
 
i
n
d
e
x
 
`
O
b
j
e
c
t
T
y
p
e
:
:
b
a
s
e
_
p
l
a
n
_
t
y
p
e
_
i
n
d
e
x
`
 
a
n
d
 
B
a
s
e
P
l
a
n
 
n
o
d
e
s
 
h
o
l
d
)
.
 
 
 
 
/
/
/
 
`
N
o
n
e
`
 
f
o
r
 
a
 
n
e
g
a
t
i
v
e
 
i
n
d
e
x
,
 
o
n
e
 
p
a
s
t
 
t
h
e
 
a
r
r
a
y
,
 
o
r
 
a
 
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
 
n
a
m
e
 
 
 
 
/
/
/
 
w
i
t
h
o
u
t
 
a
 
s
e
c
t
i
o
n
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
b
u
i
l
d
i
n
g
_
t
y
p
e
_
a
t
(
&
s
e
l
f
,
 
i
n
d
e
x
:
 
i
3
2
)
 
-
>
 
O
p
t
i
o
n
<
&
O
b
j
e
c
t
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
t
y
p
e
_
a
r
r
a
y
_
a
t
(
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
,
 
i
n
d
e
x
)
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
o
n
e
 
s
c
e
n
a
r
i
o
 
B
a
s
e
P
l
a
n
 
t
o
k
e
n
 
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
 
n
a
t
i
v
e
 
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
y
 
o
n
l
y
,
 
m
a
t
c
h
i
n
g
 
 
 
 
/
/
/
 
`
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
C
l
a
s
s
_
_
F
i
n
d
I
n
d
e
x
B
y
N
a
m
e
 
@
 
0
x
0
0
4
5
E
7
B
0
`
 
u
s
e
d
 
b
y
 
 
 
 
/
/
/
 
`
F
U
N
_
0
0
4
2
E
B
E
0
`
,
 
a
n
d
 
r
e
t
u
r
n
 
i
t
s
 
o
r
d
e
r
e
d
 
i
n
d
e
x
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
b
u
i
l
d
i
n
g
_
t
y
p
e
_
i
n
d
e
x
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
i
3
2
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
t
y
p
e
_
a
r
r
a
y
_
i
n
d
e
x
(
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
,
 
i
d
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
i
d
s
 
o
f
 
o
n
e
 
n
a
t
i
v
e
 
T
e
c
h
n
o
T
y
p
e
 
a
r
r
a
y
 
(
`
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
C
l
a
s
s
:
:
A
r
r
a
y
`
 
 
 
 
/
/
/
 
`
0
x
A
8
E
3
4
C
`
,
 
`
U
n
i
t
T
y
p
e
C
l
a
s
s
:
:
A
r
r
a
y
`
 
`
0
x
A
8
3
C
E
4
`
,
 
`
A
i
r
c
r
a
f
t
T
y
p
e
C
l
a
s
s
:
:
 
 
 
 
/
/
/
 
A
r
r
a
y
`
 
`
0
x
A
8
B
2
1
C
`
,
 
`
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
C
l
a
s
s
:
:
A
r
r
a
y
`
 
`
0
x
A
8
3
C
6
C
`
)
,
 
i
n
 
i
n
d
e
x
 
 
 
 
/
/
/
 
o
r
d
e
r
:
 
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
y
'
s
 
f
i
r
s
t
 
s
p
e
l
l
i
n
g
 
o
f
 
e
a
c
h
 
i
d
e
n
t
i
t
y
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
t
y
p
e
_
a
r
r
a
y
_
i
d
s
(
&
s
e
l
f
,
 
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
)
 
-
>
 
&
[
S
t
r
i
n
g
]
 
{
 
 
 
 
 
 
 
 
m
a
t
c
h
 
c
a
t
e
g
o
r
y
 
{
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
I
n
f
a
n
t
r
y
 
=
>
 
&
s
e
l
f
.
i
n
f
a
n
t
r
y
_
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
V
e
h
i
c
l
e
 
=
>
 
&
s
e
l
f
.
v
e
h
i
c
l
e
_
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
A
i
r
c
r
a
f
t
 
=
>
 
&
s
e
l
f
.
a
i
r
c
r
a
f
t
_
i
d
s
,
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
 
=
>
 
&
s
e
l
f
.
b
u
i
l
d
i
n
g
_
i
d
s
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
t
y
p
e
 
a
t
 
n
a
t
i
v
e
 
a
r
r
a
y
 
i
n
d
e
x
 
`
i
n
d
e
x
`
 
o
f
 
`
c
a
t
e
g
o
r
y
`
'
s
 
a
r
r
a
y
;
 
`
N
o
n
e
`
 
 
 
 
/
/
/
 
f
o
r
 
a
 
n
e
g
a
t
i
v
e
 
i
n
d
e
x
,
 
o
n
e
 
p
a
s
t
 
t
h
e
 
a
r
r
a
y
,
 
o
r
 
a
 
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
 
n
a
m
e
 
 
 
 
/
/
/
 
w
i
t
h
o
u
t
 
a
 
s
e
c
t
i
o
n
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
t
y
p
e
_
a
r
r
a
y
_
a
t
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
 
 
 
 
 
 
 
i
n
d
e
x
:
 
i
3
2
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
&
O
b
j
e
c
t
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
i
d
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
.
t
y
p
e
_
a
r
r
a
y
_
i
d
s
(
c
a
t
e
g
o
r
y
)
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
u
s
i
z
e
:
:
t
r
y
_
f
r
o
m
(
i
n
d
e
x
)
.
o
k
(
)
?
)
?
;
 
 
 
 
 
 
 
 
s
e
l
f
.
o
b
j
e
c
t
_
i
n
_
c
a
t
e
g
o
r
y
(
c
a
t
e
g
o
r
y
,
 
i
d
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
n
a
t
i
v
e
 
a
r
r
a
y
 
i
n
d
e
x
 
(
`
+
0
x
D
F
8
`
)
 
o
f
 
`
i
d
`
 
i
n
 
`
c
a
t
e
g
o
r
y
`
'
s
 
a
r
r
a
y
.
 
 
 
 
p
u
b
 
f
n
 
t
y
p
e
_
a
r
r
a
y
_
i
n
d
e
x
(
&
s
e
l
f
,
 
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
i
3
2
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
t
y
p
e
_
a
r
r
a
y
_
i
n
d
i
c
e
s
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
i
d
)
 
 
 
 
}
 
 
 
 
/
/
/
 
I
n
s
t
a
l
l
e
d
 
A
r
e
s
 
B
u
i
l
d
i
n
g
 
F
i
n
d
1
0
0
0
7
E
5
0
,
 
s
h
a
r
e
d
 
w
i
t
h
 
B
u
i
l
t
A
t
'
s
 
c
u
r
r
e
n
t
-
p
a
s
s
 
 
 
 
/
/
/
 
v
e
c
t
o
r
 
r
e
a
d
e
r
.
 
R
u
n
t
i
m
e
 
u
p
g
r
a
d
e
 
q
u
e
r
i
e
s
 
u
s
e
 
t
h
e
 
c
u
r
r
e
n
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
 
I
D
s
,
 
 
 
 
/
/
/
 
r
e
j
e
c
t
i
n
g
 
n
o
n
e
/
<
n
o
n
e
>
 
b
e
f
o
r
e
 
t
h
e
 
f
i
r
s
t
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
s
t
o
r
e
d
-
I
D
 
h
i
t
.
 
 
 
 
p
u
b
 
f
n
 
a
r
e
s
_
f
i
n
d
_
b
u
i
l
d
i
n
g
(
&
s
e
l
f
,
 
t
o
k
e
n
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
i
3
2
>
 
{
 
 
 
 
 
 
 
 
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
n
a
t
i
v
e
_
p
r
o
c
e
s
s
i
n
g
:
:
a
r
e
s
_
t
y
p
e
_
i
n
d
e
x
_
o
f
_
n
a
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
t
o
k
e
n
,
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
t
y
p
e
_
a
r
r
a
y
_
i
d
s
(
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
S
t
r
i
n
g
:
:
a
s
_
s
t
r
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
.
m
a
p
(
|
i
n
d
e
x
|
 
i
3
2
:
:
t
r
y
_
f
r
o
m
(
i
n
d
e
x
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
 
e
x
c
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
 
i
3
2
 
i
n
d
e
x
 
s
p
a
c
e
"
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
a
 
T
a
s
k
F
o
r
c
e
 
m
e
m
b
e
r
 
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
 
e
x
a
c
t
 
n
a
t
i
v
e
 
f
a
m
i
l
y
 
o
r
d
e
r
 
u
s
e
d
 
 
 
 
/
/
/
 
b
y
 
`
g
a
m
e
m
d
.
e
x
e
 
0
x
0
0
4
C
4
E
F
0
`
:
 
I
n
f
a
n
t
r
y
,
 
U
n
i
t
,
 
t
h
e
n
 
A
i
r
c
r
a
f
t
.
 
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
 
 
 
 
/
/
/
 
i
s
 
n
e
v
e
r
 
s
e
a
r
c
h
e
d
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
t
a
s
k
_
f
o
r
c
e
_
m
e
m
b
e
r
_
o
b
j
e
c
t
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
O
b
j
e
c
t
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
k
e
y
 
=
 
u
p
p
e
r
_
n
a
m
e
_
k
e
y
(
i
d
)
;
 
 
 
 
 
 
 
 
[
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
I
n
f
a
n
t
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
V
e
h
i
c
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
A
i
r
c
r
a
f
t
,
 
 
 
 
 
 
 
 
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
f
i
n
d
_
m
a
p
(
|
c
a
t
e
g
o
r
y
|
 
s
e
l
f
.
o
b
j
e
c
t
_
i
n
_
c
a
t
e
g
o
r
y
(
c
a
t
e
g
o
r
y
,
 
&
k
e
y
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
A
I
T
r
i
g
g
e
r
 
t
o
k
e
n
 
6
 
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
 
e
x
a
c
t
 
n
a
t
i
v
e
 
f
a
m
i
l
y
 
o
r
d
e
r
 
u
s
e
d
 
 
 
 
/
/
/
 
b
y
 
`
g
a
m
e
m
d
.
e
x
e
 
0
x
0
0
4
1
F
7
7
D
.
.
0
x
0
0
4
1
F
7
E
4
`
:
 
I
n
f
a
n
t
r
y
,
 
U
n
i
t
,
 
A
i
r
c
r
a
f
t
,
 
 
 
 
/
/
/
 
t
h
e
n
 
B
u
i
l
d
i
n
g
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
a
i
_
t
r
i
g
g
e
r
_
o
b
j
e
c
t
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
O
b
j
e
c
t
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
k
e
y
 
=
 
u
p
p
e
r
_
n
a
m
e
_
k
e
y
(
i
d
)
;
 
 
 
 
 
 
 
 
[
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
I
n
f
a
n
t
r
y
,
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
V
e
h
i
c
l
e
,
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
A
i
r
c
r
a
f
t
,
 
 
 
 
 
 
 
 
 
 
 
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
,
 
 
 
 
 
 
 
 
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
f
i
n
d
_
m
a
p
(
|
c
a
t
e
g
o
r
y
|
 
s
e
l
f
.
o
b
j
e
c
t
_
i
n
_
c
a
t
e
g
o
r
y
(
c
a
t
e
g
o
r
y
,
 
&
k
e
y
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
F
i
r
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
e
d
 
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
 
w
h
o
s
e
 
m
e
r
g
e
d
 
A
R
T
 
`
T
o
O
v
e
r
l
a
y
=
`
 
r
e
s
o
l
v
e
s
 
t
o
 
 
 
 
/
/
/
 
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
e
d
 
o
v
e
r
l
a
y
.
 
N
a
t
i
v
e
 
s
t
o
p
s
 
o
n
 
t
h
i
s
 
f
i
r
s
t
 
m
a
t
c
h
 
e
v
e
n
 
w
h
e
n
 
t
h
a
t
 
 
 
 
/
/
/
 
t
y
p
e
 
i
s
 
l
a
t
e
r
 
r
e
j
e
c
t
e
d
 
a
s
 
`
U
n
s
e
l
l
a
b
l
e
=
`
.
 
 
 
 
p
u
b
 
f
n
 
f
i
r
s
t
_
b
u
i
l
d
i
n
g
_
t
y
p
e
_
f
o
r
_
o
v
e
r
l
a
y
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
_
i
d
:
 
u
8
,
 
 
 
 
 
 
 
 
o
v
e
r
l
a
y
s
:
 
&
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
o
v
e
r
l
a
y
_
t
y
p
e
s
:
:
O
v
e
r
l
a
y
T
y
p
e
R
e
g
i
s
t
r
y
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
&
O
b
j
e
c
t
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
.
i
t
e
r
(
)
.
f
i
n
d
(
|
o
b
j
e
c
t
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
=
=
 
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
o
b
j
e
c
t
_
t
y
p
e
:
:
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
o
b
j
e
c
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
t
o
_
o
v
e
r
l
a
y
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
d
e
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
n
a
m
e
|
 
o
v
e
r
l
a
y
s
.
i
d
_
f
o
r
_
n
a
m
e
(
n
a
m
e
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
=
=
 
S
o
m
e
(
o
v
e
r
l
a
y
_
i
d
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
e
c
h
n
o
T
y
p
e
 
v
i
r
t
u
a
l
 
`
+
0
x
8
4
`
,
 
t
h
e
 
c
o
s
t
 
a
 
H
o
u
s
e
 
p
a
y
s
 
f
o
r
 
`
o
b
j
e
c
t
`
.
 
 
 
 
/
/
/
 
 
 
 
/
/
/
 
`
T
e
c
h
n
o
T
y
p
e
C
l
a
s
s
:
:
C
o
s
t
_
O
f
 
@
 
0
x
0
0
7
1
1
F
0
0
`
 
(
I
n
f
a
n
t
r
y
,
 
U
n
i
t
 
a
n
d
 
A
i
r
c
r
a
f
t
 
 
 
 
/
/
/
 
t
y
p
e
s
)
 
r
e
t
u
r
n
s
 
t
h
e
 
t
y
p
e
'
s
 
v
i
r
t
u
a
l
 
`
+
0
x
A
C
`
 
c
o
s
t
 
(
[
`
S
e
l
f
:
:
t
y
p
e
_
c
o
s
t
`
]
)
 
 
 
 
/
/
/
 
f
o
r
 
a
 
n
u
l
l
 
H
o
u
s
e
;
 
o
t
h
e
r
w
i
s
e
 
i
t
 
s
t
o
r
e
s
 
t
h
e
 
c
o
u
n
t
r
y
 
f
a
c
t
o
r
 
 
 
 
/
/
/
 
(
`
0
x
0
0
5
0
B
D
F
0
`
)
 
a
n
d
 
t
h
e
 
F
a
c
t
o
r
y
P
l
a
n
t
 
f
a
c
t
o
r
 
(
`
0
x
0
0
5
0
B
E
B
0
`
)
 
a
s
 
f
l
o
a
t
s
 
 
 
 
/
/
/
 
a
n
d
 
r
e
t
u
r
n
s
 
`
f
t
o
l
(
c
o
s
t
 
*
 
p
l
a
n
t
 
*
 
c
o
u
n
t
r
y
)
`
 
(
`
0
x
0
0
7
1
1
F
3
5
.
.
0
x
0
0
7
1
1
F
4
1
`
)
.
 
 
 
 
/
/
/
 
T
h
e
 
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
 
o
v
e
r
r
i
d
e
 
`
0
x
0
0
4
5
E
D
D
0
`
 
a
d
j
u
s
t
s
 
i
t
s
 
a
c
t
u
a
l
 
c
o
s
t
 
 
 
 
/
/
/
 
(
v
i
r
t
u
a
l
 
`
+
0
x
A
C
`
 
=
 
`
0
x
0
0
4
5
E
D
5
0
`
)
 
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
d
d
s
 
t
h
e
 
h
a
l
v
e
d
 
s
u
m
 
o
f
 
 
 
 
/
/
/
 
b
o
t
h
 
P
a
d
A
i
r
c
r
a
f
t
 
c
o
s
t
s
 
w
h
e
n
 
i
t
 
b
u
n
d
l
e
s
 
t
h
e
m
,
 
a
n
d
 
a
d
d
s
 
i
t
s
 
F
r
e
e
U
n
i
t
'
s
 
 
 
 
/
/
/
 
c
o
s
t
,
 
c
l
a
m
p
i
n
g
 
o
n
l
y
 
t
h
a
t
 
a
r
m
 
a
t
 
z
e
r
o
 
(
`
0
x
0
0
4
5
E
E
4
7
.
.
0
x
0
0
4
5
E
E
5
0
`
)
.
 
 
 
 
/
/
/
 
N
a
t
i
v
e
 
c
o
m
p
a
r
i
s
o
n
:
 
`
t
o
o
l
s
/
s
p
a
t
i
a
l
_
o
r
a
c
l
e
/
c
o
s
t
_
o
f
`
.
 
 
 
 
p
u
b
 
f
n
 
c
o
s
t
_
o
f
(
&
s
e
l
f
,
 
o
b
j
e
c
t
:
 
&
O
b
j
e
c
t
T
y
p
e
,
 
h
o
u
s
e
:
 
O
p
t
i
o
n
<
&
H
o
u
s
e
C
o
s
t
F
a
c
t
o
r
s
>
)
 
-
>
 
i
3
2
 
{
 
 
 
 
 
 
 
 
l
e
t
 
c
o
s
t
 
=
 
s
e
l
f
.
a
d
j
u
s
t
e
d
_
c
o
s
t
(
o
b
j
e
c
t
,
 
h
o
u
s
e
)
;
 
 
 
 
 
 
 
 
i
f
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
!
=
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
c
o
s
t
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
c
o
s
t
 
=
 
c
o
s
t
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
(
f
i
r
s
t
,
 
s
e
c
o
n
d
)
)
 
=
 
s
e
l
f
.
b
u
n
d
l
e
d
_
p
a
d
_
a
i
r
c
r
a
f
t
(
o
b
j
e
c
t
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
p
a
d
s
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
d
j
u
s
t
e
d
_
c
o
s
t
(
s
e
c
o
n
d
,
 
h
o
u
s
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
w
r
a
p
p
i
n
g
_
a
d
d
(
s
e
l
f
.
a
d
j
u
s
t
e
d
_
c
o
s
t
(
f
i
r
s
t
,
 
h
o
u
s
e
)
)
;
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
 
=
 
c
o
s
t
.
w
r
a
p
p
i
n
g
_
a
d
d
(
p
a
d
s
 
/
 
2
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
m
a
t
c
h
 
o
b
j
e
c
t
 
 
 
 
 
 
 
 
 
 
 
 
.
f
r
e
e
_
u
n
i
t
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
d
e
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
n
a
m
e
|
 
s
e
l
f
.
o
b
j
e
c
t
(
n
a
m
e
)
)
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
S
o
m
e
(
f
r
e
e
)
 
=
>
 
c
o
s
t
.
w
r
a
p
p
i
n
g
_
a
d
d
(
s
e
l
f
.
a
d
j
u
s
t
e
d
_
c
o
s
t
(
f
r
e
e
,
 
h
o
u
s
e
)
)
.
m
a
x
(
0
)
,
 
 
 
 
 
 
 
 
 
 
 
 
N
o
n
e
 
=
>
 
c
o
s
t
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
`
0
x
0
0
7
1
1
F
0
0
`
 
o
v
e
r
 
t
h
e
 
t
y
p
e
'
s
 
v
i
r
t
u
a
l
 
`
+
0
x
A
C
`
 
c
o
s
t
 
(
[
`
S
e
l
f
:
:
t
y
p
e
_
c
o
s
t
`
]
)
.
 
 
 
 
f
n
 
a
d
j
u
s
t
e
d
_
c
o
s
t
(
&
s
e
l
f
,
 
o
b
j
e
c
t
:
 
&
O
b
j
e
c
t
T
y
p
e
,
 
h
o
u
s
e
:
 
O
p
t
i
o
n
<
&
H
o
u
s
e
C
o
s
t
F
a
c
t
o
r
s
>
)
 
-
>
 
i
3
2
 
{
 
 
 
 
 
 
 
 
l
e
t
 
c
o
s
t
 
=
 
s
e
l
f
.
t
y
p
e
_
c
o
s
t
(
o
b
j
e
c
t
)
;
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
a
r
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
h
o
u
s
e
.
m
a
p
_
o
r
(
c
o
s
t
,
 
|
h
o
u
s
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
h
o
u
s
e
.
a
r
e
s
_
a
d
j
u
s
t
(
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
c
o
s
t
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
f
a
c
t
o
r
_
s
l
o
t
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
a
r
e
s
_
p
r
o
d
u
c
t
i
o
n
(
)
.
f
a
c
t
o
r
y
_
p
l
a
n
t
_
m
u
l
t
i
p
l
i
e
r
(
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
)
 
 
 
 
 
 
 
 
 
 
 
 
}
)
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
h
o
u
s
e
.
m
a
p
_
o
r
(
c
o
s
t
,
 
|
h
o
u
s
e
|
 
h
o
u
s
e
.
a
d
j
u
s
t
(
c
o
s
t
,
 
o
b
j
e
c
t
.
f
a
c
t
o
r
_
s
l
o
t
(
)
)
)
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
t
w
o
 
P
a
d
A
i
r
c
r
a
f
t
 
a
 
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
 
b
u
n
d
l
e
s
 
i
n
t
o
 
i
t
s
 
p
r
i
c
e
:
 
w
i
t
h
 
 
 
 
/
/
/
 
`
S
e
p
a
r
a
t
e
A
i
r
c
r
a
f
t
=
n
o
`
,
 
w
h
e
n
 
i
t
 
i
s
 
t
h
e
 
f
i
r
s
t
 
`
D
o
c
k
=
`
 
o
f
 
t
h
e
 
f
i
r
s
t
 
 
 
 
/
/
/
 
P
a
d
A
i
r
c
r
a
f
t
 
(
`
0
x
0
0
4
5
E
D
6
3
.
.
0
x
0
0
4
5
E
D
7
D
`
)
.
 
 
 
 
f
n
 
b
u
n
d
l
e
d
_
p
a
d
_
a
i
r
c
r
a
f
t
(
&
s
e
l
f
,
 
o
b
j
e
c
t
:
 
&
O
b
j
e
c
t
T
y
p
e
)
 
-
>
 
O
p
t
i
o
n
<
(
&
O
b
j
e
c
t
T
y
p
e
,
 
&
O
b
j
e
c
t
T
y
p
e
)
>
 
{
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
g
e
n
e
r
a
l
.
s
e
p
a
r
a
t
e
_
a
i
r
c
r
a
f
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
[
f
i
r
s
t
_
i
d
,
 
s
e
c
o
n
d
_
i
d
,
 
.
.
]
 
=
 
s
e
l
f
.
g
e
n
e
r
a
l
.
p
a
d
_
a
i
r
c
r
a
f
t
_
t
y
p
e
s
.
a
s
_
s
l
i
c
e
(
)
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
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
 
s
e
c
o
n
d
)
 
=
 
(
s
e
l
f
.
o
b
j
e
c
t
(
f
i
r
s
t
_
i
d
)
?
,
 
s
e
l
f
.
o
b
j
e
c
t
(
s
e
c
o
n
d
_
i
d
)
?
)
;
 
 
 
 
 
 
 
 
f
i
r
s
t
 
 
 
 
 
 
 
 
 
 
 
 
.
d
o
c
k
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
r
s
t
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
d
o
c
k
|
 
d
o
c
k
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
&
o
b
j
e
c
t
.
i
d
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
t
h
e
n
_
s
o
m
e
(
(
f
i
r
s
t
,
 
s
e
c
o
n
d
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
e
c
h
n
o
T
y
p
e
 
v
i
r
t
u
a
l
 
`
+
0
x
A
C
`
 
(
G
e
t
C
o
s
t
)
:
 
`
C
o
s
t
=
`
 
(
`
0
x
0
0
7
1
1
E
B
0
`
)
,
 
o
r
 
a
 
 
 
 
/
/
/
 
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
'
s
 
[
`
S
e
l
f
:
:
b
u
i
l
d
i
n
g
_
a
c
t
u
a
l
_
c
o
s
t
`
]
 
(
`
0
x
0
0
4
5
E
D
5
0
`
)
.
 
 
 
 
p
u
b
 
f
n
 
t
y
p
e
_
c
o
s
t
(
&
s
e
l
f
,
 
o
b
j
e
c
t
:
 
&
O
b
j
e
c
t
T
y
p
e
)
 
-
>
 
i
3
2
 
{
 
 
 
 
 
 
 
 
i
f
 
o
b
j
e
c
t
.
c
a
t
e
g
o
r
y
 
=
=
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
:
:
B
u
i
l
d
i
n
g
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
b
u
i
l
d
i
n
g
_
a
c
t
u
a
l
_
c
o
s
t
(
o
b
j
e
c
t
)
 
 
 
 
 
 
 
 
}
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
c
o
s
t
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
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
 
v
i
r
t
u
a
l
 
`
+
0
x
A
C
`
 
v
a
l
u
e
.
 
W
a
l
l
 
s
a
l
e
 
i
n
v
o
k
e
s
 
a
n
d
 
d
i
s
c
a
r
d
s
 
i
t
;
 
 
 
 
/
/
/
 
r
e
c
e
i
v
e
r
 
a
n
g
e
r
 
u
s
e
s
 
t
h
e
 
s
a
m
e
 
a
u
t
h
o
r
i
t
y
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
b
u
i
l
d
i
n
g
_
a
c
t
u
a
l
_
c
o
s
t
(
&
s
e
l
f
,
 
o
b
j
e
c
t
:
 
&
O
b
j
e
c
t
T
y
p
e
)
 
-
>
 
i
3
2
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
v
a
l
u
e
 
=
 
o
b
j
e
c
t
.
c
o
s
t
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
(
f
i
r
s
t
,
 
s
e
c
o
n
d
)
)
 
=
 
s
e
l
f
.
b
u
n
d
l
e
d
_
p
a
d
_
a
i
r
c
r
a
f
t
(
o
b
j
e
c
t
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
a
l
u
e
 
=
 
v
a
l
u
e
.
w
r
a
p
p
i
n
g
_
s
u
b
(
f
i
r
s
t
.
c
o
s
t
.
w
r
a
p
p
i
n
g
_
a
d
d
(
s
e
c
o
n
d
.
c
o
s
t
)
 
/
 
2
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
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
r
e
e
_
u
n
i
t
)
 
=
 
o
b
j
e
c
t
.
f
r
e
e
_
u
n
i
t
.
a
s
_
d
e
r
e
f
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
a
l
u
e
 
=
 
v
a
l
u
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
w
r
a
p
p
i
n
g
_
s
u
b
(
s
e
l
f
.
o
b
j
e
c
t
(
f
r
e
e
_
u
n
i
t
)
.
m
a
p
_
o
r
(
0
,
 
|
f
r
e
e
|
 
f
r
e
e
.
c
o
s
t
)
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
x
(
0
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
v
a
l
u
e
 
 
 
 
}
 
 
 
 
/
/
/
 
L
o
o
k
 
u
p
 
a
 
T
e
r
r
a
i
n
O
b
j
e
c
t
T
y
p
e
 
b
y
 
s
e
c
t
i
o
n
 
n
a
m
e
,
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
.
 
 
 
 
/
/
/
 
S
h
o
r
t
 
n
a
m
e
s
 
u
s
e
 
a
 
s
t
a
c
k
 
k
e
y
 
i
n
s
t
e
a
d
 
o
f
 
a
l
l
o
c
a
t
i
n
g
 
a
 
t
e
m
p
o
r
a
r
y
 
s
t
r
i
n
g
.
 
 
 
 
p
u
b
 
f
n
 
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
t
y
p
e
_
c
a
s
e
_
i
n
s
e
n
s
i
t
i
v
e
(
&
s
e
l
f
,
 
n
a
m
e
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
T
e
r
r
a
i
n
O
b
j
e
c
t
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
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
n
a
t
i
v
e
_
s
t
r
i
n
g
:
:
w
i
t
h
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
n
a
m
e
,
 
|
k
e
y
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
t
y
p
e
s
.
g
e
t
(
k
e
y
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
 
 
 
/
/
/
 
I
n
c
r
e
m
e
n
t
a
l
 
p
r
o
j
e
c
t
i
o
n
 
o
f
 
t
h
e
 
r
e
t
a
i
n
e
d
 
F
i
n
d
O
r
A
l
l
o
c
a
t
e
7
1
E
2
A
0
 
r
e
s
u
l
t
.
 
 
 
 
/
/
/
 
E
x
i
s
t
i
n
g
 
t
y
p
e
s
 
k
e
e
p
 
t
h
e
i
r
 
b
o
u
n
d
 
a
s
s
e
t
s
;
 
n
o
 
g
l
o
b
a
l
 
R
u
l
e
s
/
A
R
T
 
r
e
b
u
i
l
d
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
i
n
s
t
a
l
l
_
m
a
p
_
t
e
r
r
a
i
n
_
t
y
p
e
(
&
m
u
t
 
s
e
l
f
,
 
t
e
r
r
a
i
n
:
 
T
e
r
r
a
i
n
O
b
j
e
c
t
T
y
p
e
)
 
{
 
 
 
 
 
 
 
 
/
/
 
T
h
i
s
 
n
a
m
e
-
k
e
y
e
d
 
p
r
o
j
e
c
t
i
o
n
 
c
o
v
e
r
s
 
d
i
s
t
i
n
c
t
 
s
h
o
r
t
 
s
t
o
r
e
d
 
I
D
s
.
 
 
 
 
 
 
 
 
/
/
 
R
e
p
e
a
t
e
d
 
>
2
4
-
b
y
t
e
 
i
n
p
u
t
s
 
c
a
n
 
a
l
l
o
c
a
t
e
 
e
q
u
a
l
-
I
D
 
n
a
t
i
v
e
 
s
l
o
t
s
;
 
t
h
e
i
r
 
 
 
 
 
 
 
 
/
/
 
s
e
p
a
r
a
t
e
 
p
e
r
-
s
l
o
t
 
i
d
e
n
t
i
t
y
 
r
e
m
a
i
n
s
 
o
u
t
s
i
d
e
 
t
h
i
s
 
p
r
o
j
e
c
t
i
o
n
'
s
 
s
c
o
p
e
.
 
 
 
 
 
 
 
 
s
e
l
f
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
t
y
p
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
i
n
s
e
r
t
(
t
e
r
r
a
i
n
.
n
a
m
e
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
,
 
t
e
r
r
a
i
n
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
L
o
o
k
 
u
p
 
a
 
w
e
a
p
o
n
 
b
y
 
I
D
 
(
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
,
 
g
a
m
e
m
d
 
p
a
r
i
t
y
)
.
 
 
 
 
p
u
b
 
f
n
 
w
e
a
p
o
n
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
W
e
a
p
o
n
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
w
e
a
p
o
n
_
h
a
n
d
l
e
(
i
d
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
a
n
d
l
e
|
 
s
e
l
f
.
w
e
a
p
o
n
_
b
y
_
h
a
n
d
l
e
(
h
a
n
d
l
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
h
a
n
d
l
e
 
o
f
 
t
h
e
 
w
e
a
p
o
n
 
[
`
S
e
l
f
:
:
w
e
a
p
o
n
`
]
 
a
n
s
w
e
r
s
 
f
o
r
 
`
i
d
`
.
 
 
 
 
p
u
b
 
f
n
 
w
e
a
p
o
n
_
h
a
n
d
l
e
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
W
e
a
p
o
n
H
a
n
d
l
e
>
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
o
o
k
u
p
_
c
i
(
&
s
e
l
f
.
w
e
a
p
o
n
s
,
 
i
d
)
.
c
o
p
i
e
d
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
w
e
a
p
o
n
 
`
h
a
n
d
l
e
`
 
n
a
m
e
s
 
i
n
 
t
h
i
s
 
s
e
t
,
 
w
h
i
c
h
 
m
a
d
e
 
i
t
.
 
 
 
 
#
[
i
n
l
i
n
e
]
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
w
e
a
p
o
n
_
b
y
_
h
a
n
d
l
e
(
&
s
e
l
f
,
 
h
a
n
d
l
e
:
 
W
e
a
p
o
n
H
a
n
d
l
e
)
 
-
>
 
&
W
e
a
p
o
n
T
y
p
e
 
{
 
 
 
 
 
 
 
 
&
s
e
l
f
.
w
e
a
p
o
n
_
t
y
p
e
s
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
 
 
 
 
}
 
 
 
 
/
/
/
 
[
`
S
e
l
f
:
:
w
e
a
p
o
n
`
]
 
o
f
 
`
i
d
`
,
 
t
h
r
o
u
g
h
 
`
r
e
s
o
l
v
e
d
`
 
w
h
e
n
 
t
h
i
s
 
s
e
t
 
r
e
s
o
l
v
e
d
 
 
 
 
/
/
/
 
i
t
 
f
r
o
m
 
`
i
d
`
;
 
d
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
 
t
h
e
 
h
a
n
d
l
e
 
w
i
t
h
 
t
h
e
 
n
a
m
e
'
s
.
 
 
 
 
#
[
i
n
l
i
n
e
]
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
r
e
s
o
l
v
e
d
_
w
e
a
p
o
n
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
i
d
:
 
&
s
t
r
,
 
 
 
 
 
 
 
 
r
e
s
o
l
v
e
d
:
 
R
e
s
o
l
v
e
d
W
e
a
p
o
n
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
&
W
e
a
p
o
n
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
i
f
 
r
e
s
o
l
v
e
d
.
r
u
l
e
s
_
s
e
r
i
a
l
 
!
=
 
s
e
l
f
.
s
e
r
i
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
s
e
l
f
.
w
e
a
p
o
n
(
i
d
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
d
e
b
u
g
_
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
u
t
i
l
:
:
d
e
b
u
g
_
c
h
e
c
k
s
:
:
l
i
v
e
_
r
e
a
d
_
c
h
e
c
k
_
e
n
a
b
l
e
d
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
r
e
s
o
l
v
e
d
.
h
a
n
d
l
e
 
=
=
 
s
e
l
f
.
w
e
a
p
o
n
_
h
a
n
d
l
e
(
i
d
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
w
e
a
p
o
n
 
{
i
d
:
?
}
 
r
e
s
o
l
v
e
d
 
t
o
 
{
:
?
}
,
 
u
n
l
i
k
e
 
i
t
s
 
n
a
m
e
"
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
s
o
l
v
e
d
.
h
a
n
d
l
e
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
r
e
s
o
l
v
e
d
.
h
a
n
d
l
e
.
m
a
p
(
|
h
a
n
d
l
e
|
 
s
e
l
f
.
w
e
a
p
o
n
_
b
y
_
h
a
n
d
l
e
(
h
a
n
d
l
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
e
v
e
r
y
 
t
y
p
e
'
s
 
w
e
a
p
o
n
 
r
e
c
o
r
d
s
 
a
g
a
i
n
s
t
 
t
h
i
s
 
s
e
t
'
s
 
w
e
a
p
o
n
s
 
 
 
 
/
/
/
 
(
[
`
T
y
p
e
W
e
a
p
o
n
s
`
]
)
,
 
e
v
e
r
y
 
w
e
a
p
o
n
'
s
 
w
a
r
h
e
a
d
 
a
n
d
 
p
r
o
j
e
c
t
i
l
e
 
 
 
 
/
/
/
 
(
[
`
W
e
a
p
o
n
P
a
r
t
s
`
]
)
,
 
a
n
d
 
e
v
e
r
y
 
t
y
p
e
'
s
 
a
n
d
 
w
a
r
h
e
a
d
'
s
 
`
D
e
b
r
i
s
T
y
p
e
s
=
`
 
 
 
 
/
/
/
 
a
g
a
i
n
s
t
 
i
t
s
 
`
[
V
o
x
e
l
A
n
i
m
s
]
`
 
(
[
`
R
e
s
o
l
v
e
d
D
e
b
r
i
s
`
]
)
.
 
R
u
n
s
 
w
h
e
n
 
t
h
e
 
s
e
t
 
 
 
 
/
/
/
 
i
s
 
b
u
i
l
t
,
 
a
f
t
e
r
 
t
h
e
 
r
e
c
o
r
d
s
'
 
l
a
s
t
 
w
r
i
t
e
r
 
 
 
 
/
/
/
 
(
`
R
u
l
e
s
T
y
p
e
R
e
f
e
r
e
n
c
e
s
:
:
a
p
p
l
y
_
t
o
`
 
s
e
t
s
 
t
h
e
 
o
c
c
u
p
y
 
w
e
a
p
o
n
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
 
o
r
d
e
r
e
d
 
R
u
l
e
s
 
p
a
s
s
 
t
h
e
 
w
a
r
h
e
a
d
s
'
 
d
e
b
r
i
s
)
,
 
a
n
d
 
w
h
e
n
 
a
 
c
o
p
y
 
t
a
k
e
s
 
i
t
s
 
 
 
 
/
/
/
 
o
w
n
 
s
e
r
i
a
l
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
r
e
s
o
l
v
e
_
h
a
n
d
l
e
s
(
&
m
u
t
 
s
e
l
f
)
 
{
 
 
 
 
 
 
 
 
l
e
t
 
r
e
s
o
l
v
e
 
=
 
|
i
d
:
 
O
p
t
i
o
n
<
&
s
t
r
>
|
 
i
d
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
i
d
|
 
s
e
l
f
.
w
e
a
p
o
n
_
h
a
n
d
l
e
(
i
d
)
)
;
 
 
 
 
 
 
 
 
l
e
t
 
r
e
s
o
l
v
e
d
:
 
V
e
c
<
T
y
p
e
W
e
a
p
o
n
s
>
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
l
i
s
t
 
 
 
 
 
 
 
 
 
 
 
 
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
o
b
j
e
c
t
|
 
T
y
p
e
W
e
a
p
o
n
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
_
s
e
r
i
a
l
:
 
s
e
l
f
.
s
e
r
i
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
b
a
s
e
:
 
o
b
j
e
c
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
w
e
a
p
o
n
_
l
i
s
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
l
o
t
|
 
r
e
s
o
l
v
e
(
s
l
o
t
.
a
s
_
d
e
r
e
f
(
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
e
l
i
t
e
:
 
o
b
j
e
c
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
e
l
i
t
e
_
w
e
a
p
o
n
_
l
i
s
t
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
s
l
o
t
|
 
r
e
s
o
l
v
e
(
s
l
o
t
.
a
s
_
d
e
r
e
f
(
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
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
o
c
c
u
p
y
:
 
[
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
s
o
l
v
e
(
o
b
j
e
c
t
.
o
c
c
u
p
y
_
w
e
a
p
o
n
.
a
s
_
d
e
r
e
f
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
e
s
o
l
v
e
(
o
b
j
e
c
t
.
e
l
i
t
e
_
o
c
c
u
p
y
_
w
e
a
p
o
n
.
a
s
_
d
e
r
e
f
(
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
]
,
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
f
o
r
 
(
o
b
j
e
c
t
,
 
w
e
a
p
o
n
s
)
 
i
n
 
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
.
i
t
e
r
_
m
u
t
(
)
.
z
i
p
(
r
e
s
o
l
v
e
d
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
o
j
e
c
t
_
r
e
s
o
l
v
e
d
_
w
e
a
p
o
n
s
(
w
e
a
p
o
n
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
p
a
r
t
s
:
 
V
e
c
<
W
e
a
p
o
n
P
a
r
t
s
>
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
.
w
e
a
p
o
n
_
t
y
p
e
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
w
e
a
p
o
n
|
 
W
e
a
p
o
n
P
a
r
t
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
_
s
e
r
i
a
l
:
 
s
e
l
f
.
s
e
r
i
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
:
 
w
e
a
p
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
w
a
r
h
e
a
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
d
e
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
i
d
|
 
s
e
l
f
.
w
a
r
h
e
a
d
_
h
a
n
d
l
e
(
i
d
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
p
r
o
j
e
c
t
i
l
e
:
 
w
e
a
p
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
r
o
j
e
c
t
i
l
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
d
e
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
i
d
|
 
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
_
h
a
n
d
l
e
(
i
d
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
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
 
 
 
 
 
 
 
 
f
o
r
 
(
w
e
a
p
o
n
,
 
p
a
r
t
s
)
 
i
n
 
s
e
l
f
.
w
e
a
p
o
n
_
t
y
p
e
s
.
i
t
e
r
_
m
u
t
(
)
.
z
i
p
(
p
a
r
t
s
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
p
r
o
j
e
c
t
_
p
a
r
t
s
(
p
a
r
t
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
o
b
j
e
c
t
_
d
e
b
r
i
s
:
 
V
e
c
<
R
e
s
o
l
v
e
d
D
e
b
r
i
s
>
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
l
i
s
t
 
 
 
 
 
 
 
 
 
 
 
 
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
o
b
j
e
c
t
|
 
s
e
l
f
.
r
e
s
o
l
v
e
_
d
e
b
r
i
s
(
&
o
b
j
e
c
t
.
d
e
b
r
i
s
_
t
y
p
e
s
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
o
b
j
e
c
t
,
 
d
e
b
r
i
s
)
 
i
n
 
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
.
i
t
e
r
_
m
u
t
(
)
.
z
i
p
(
o
b
j
e
c
t
_
d
e
b
r
i
s
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
o
b
j
e
c
t
.
p
r
o
j
e
c
t
_
r
e
s
o
l
v
e
d
_
d
e
b
r
i
s
(
d
e
b
r
i
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
w
a
r
h
e
a
d
_
d
e
b
r
i
s
:
 
V
e
c
<
R
e
s
o
l
v
e
d
D
e
b
r
i
s
>
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
.
w
a
r
h
e
a
d
_
t
y
p
e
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
w
a
r
h
e
a
d
|
 
s
e
l
f
.
r
e
s
o
l
v
e
_
d
e
b
r
i
s
(
&
w
a
r
h
e
a
d
.
d
e
b
r
i
s
_
t
y
p
e
s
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
w
a
r
h
e
a
d
,
 
d
e
b
r
i
s
)
 
i
n
 
s
e
l
f
.
w
a
r
h
e
a
d
_
t
y
p
e
s
.
i
t
e
r
_
m
u
t
(
)
.
z
i
p
(
w
a
r
h
e
a
d
_
d
e
b
r
i
s
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
.
p
r
o
j
e
c
t
_
r
e
s
o
l
v
e
d
_
d
e
b
r
i
s
(
d
e
b
r
i
s
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
f
.
r
a
d
i
a
t
i
o
n
_
s
i
t
e
_
w
a
r
h
e
a
d
 
=
 
s
e
l
f
.
w
a
r
h
e
a
d
_
h
a
n
d
l
e
(
&
s
e
l
f
.
r
a
d
i
a
t
i
o
n
.
s
i
t
e
_
w
a
r
h
e
a
d
)
;
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
w
a
r
h
e
a
d
 
`
[
R
a
d
i
a
t
i
o
n
]
 
R
a
d
S
i
t
e
W
a
r
h
e
a
d
=
`
 
n
a
m
e
s
,
 
a
s
 
 
 
 
/
/
/
 
[
`
S
e
l
f
:
:
w
a
r
h
e
a
d
`
]
 
a
n
s
w
e
r
s
 
f
o
r
 
i
t
,
 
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
 
h
a
n
d
l
e
 
t
h
i
s
 
s
e
t
 
 
 
 
/
/
/
 
r
e
s
o
l
v
e
d
;
 
d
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
 
i
t
 
w
i
t
h
 
t
h
e
 
n
a
m
e
'
s
.
 
 
 
 
#
[
i
n
l
i
n
e
]
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
r
a
d
i
a
t
i
o
n
_
s
i
t
e
_
w
a
r
h
e
a
d
(
&
s
e
l
f
)
 
-
>
 
O
p
t
i
o
n
<
&
W
a
r
h
e
a
d
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
d
e
b
u
g
_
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
u
t
i
l
:
:
d
e
b
u
g
_
c
h
e
c
k
s
:
:
l
i
v
e
_
r
e
a
d
_
c
h
e
c
k
_
e
n
a
b
l
e
d
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
s
e
l
f
.
r
a
d
i
a
t
i
o
n
_
s
i
t
e
_
w
a
r
h
e
a
d
 
=
=
 
s
e
l
f
.
w
a
r
h
e
a
d
_
h
a
n
d
l
e
(
&
s
e
l
f
.
r
a
d
i
a
t
i
o
n
.
s
i
t
e
_
w
a
r
h
e
a
d
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
R
a
d
S
i
t
e
W
a
r
h
e
a
d
 
r
e
s
o
l
v
e
d
 
t
o
 
{
:
?
}
,
 
u
n
l
i
k
e
 
i
t
s
 
n
a
m
e
 
{
:
?
}
"
,
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
r
a
d
i
a
t
i
o
n
_
s
i
t
e
_
w
a
r
h
e
a
d
,
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
r
a
d
i
a
t
i
o
n
.
s
i
t
e
_
w
a
r
h
e
a
d
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
s
e
l
f
.
r
a
d
i
a
t
i
o
n
_
s
i
t
e
_
w
a
r
h
e
a
d
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
a
n
d
l
e
|
 
s
e
l
f
.
w
a
r
h
e
a
d
_
b
y
_
h
a
n
d
l
e
(
h
a
n
d
l
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
`
n
a
m
e
s
`
,
 
a
 
`
D
e
b
r
i
s
T
y
p
e
s
=
`
 
l
i
s
t
,
 
a
s
 
t
h
i
s
 
s
e
t
 
r
e
s
o
l
v
e
s
 
i
t
.
 
 
 
 
f
n
 
r
e
s
o
l
v
e
_
d
e
b
r
i
s
(
&
s
e
l
f
,
 
n
a
m
e
s
:
 
&
[
S
t
r
i
n
g
]
)
 
-
>
 
R
e
s
o
l
v
e
d
D
e
b
r
i
s
 
{
 
 
 
 
 
 
 
 
R
e
s
o
l
v
e
d
D
e
b
r
i
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
u
l
e
s
_
s
e
r
i
a
l
:
 
s
e
l
f
.
s
e
r
i
a
l
,
 
 
 
 
 
 
 
 
 
 
 
 
t
y
p
e
s
:
 
n
a
m
e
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
n
a
m
e
|
 
s
e
l
f
.
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
_
i
d
_
b
y
_
n
a
m
e
(
n
a
m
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
,
 
 
 
 
 
 
 
 
}
 
 
 
 
}
 
 
 
 
/
/
/
 
`
o
b
j
e
c
t
`
'
s
 
`
D
e
b
r
i
s
T
y
p
e
s
=
`
 
a
s
 
`
[
V
o
x
e
l
A
n
i
m
s
]
`
 
t
y
p
e
s
,
 
i
n
 
l
i
s
t
 
o
r
d
e
r
,
 
 
 
 
/
/
/
 
`
N
o
n
e
`
 
f
o
r
 
a
 
n
a
m
e
 
n
o
n
e
 
h
a
s
:
 
t
h
e
 
i
d
s
 
t
h
i
s
 
s
e
t
 
r
e
s
o
l
v
e
d
 
w
h
e
n
 
i
t
 
h
o
l
d
s
 
 
 
 
/
/
/
 
`
o
b
j
e
c
t
`
,
 
e
l
s
e
 
e
a
c
h
 
n
a
m
e
 
l
o
o
k
e
d
 
u
p
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
o
b
j
e
c
t
_
d
e
b
r
i
s
_
t
y
p
e
s
<
'
a
>
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
o
b
j
e
c
t
:
 
&
'
a
 
O
b
j
e
c
t
T
y
p
e
,
 
 
 
 
)
 
-
>
 
s
t
d
:
:
b
o
r
r
o
w
:
:
C
o
w
<
'
a
,
 
[
O
p
t
i
o
n
<
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
>
]
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
d
e
b
r
i
s
_
t
y
p
e
s
(
&
o
b
j
e
c
t
.
d
e
b
r
i
s
_
t
y
p
e
s
,
 
o
b
j
e
c
t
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
d
e
b
r
i
s
(
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
`
w
a
r
h
e
a
d
`
'
s
 
`
D
e
b
r
i
s
T
y
p
e
s
=
`
,
 
a
s
 
[
`
S
e
l
f
:
:
o
b
j
e
c
t
_
d
e
b
r
i
s
_
t
y
p
e
s
`
]
 
r
e
a
d
s
 
a
 
 
 
 
/
/
/
 
t
y
p
e
'
s
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
w
a
r
h
e
a
d
_
d
e
b
r
i
s
_
t
y
p
e
s
<
'
a
>
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
w
a
r
h
e
a
d
:
 
&
'
a
 
W
a
r
h
e
a
d
T
y
p
e
,
 
 
 
 
)
 
-
>
 
s
t
d
:
:
b
o
r
r
o
w
:
:
C
o
w
<
'
a
,
 
[
O
p
t
i
o
n
<
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
>
]
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
d
e
b
r
i
s
_
t
y
p
e
s
(
&
w
a
r
h
e
a
d
.
d
e
b
r
i
s
_
t
y
p
e
s
,
 
w
a
r
h
e
a
d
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
d
e
b
r
i
s
(
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
`
n
a
m
e
s
`
 
t
h
r
o
u
g
h
 
`
r
e
s
o
l
v
e
d
`
 
w
h
e
n
 
t
h
i
s
 
s
e
t
 
r
e
s
o
l
v
e
d
 
i
t
;
 
d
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
 
 
 
 
/
/
/
 
c
o
m
p
a
r
e
 
t
h
e
 
i
d
s
 
w
i
t
h
 
t
h
e
 
n
a
m
e
s
'
.
 
 
 
 
f
n
 
d
e
b
r
i
s
_
t
y
p
e
s
<
'
a
>
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
n
a
m
e
s
:
 
&
[
S
t
r
i
n
g
]
,
 
 
 
 
 
 
 
 
r
e
s
o
l
v
e
d
:
 
&
'
a
 
R
e
s
o
l
v
e
d
D
e
b
r
i
s
,
 
 
 
 
)
 
-
>
 
s
t
d
:
:
b
o
r
r
o
w
:
:
C
o
w
<
'
a
,
 
[
O
p
t
i
o
n
<
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
>
]
>
 
{
 
 
 
 
 
 
 
 
i
f
 
r
e
s
o
l
v
e
d
.
r
u
l
e
s
_
s
e
r
i
a
l
 
!
=
 
s
e
l
f
.
s
e
r
i
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
s
t
d
:
:
b
o
r
r
o
w
:
:
C
o
w
:
:
O
w
n
e
d
(
s
e
l
f
.
r
e
s
o
l
v
e
_
d
e
b
r
i
s
(
n
a
m
e
s
)
.
t
y
p
e
s
.
i
n
t
o
_
v
e
c
(
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
d
e
b
u
g
_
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
u
t
i
l
:
:
d
e
b
u
g
_
c
h
e
c
k
s
:
:
l
i
v
e
_
r
e
a
d
_
c
h
e
c
k
_
e
n
a
b
l
e
d
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
r
e
s
o
l
v
e
d
.
t
y
p
e
s
 
=
=
 
s
e
l
f
.
r
e
s
o
l
v
e
_
d
e
b
r
i
s
(
n
a
m
e
s
)
.
t
y
p
e
s
,
 
 
 
 
 
 
 
 
 
 
 
 
"
d
e
b
r
i
s
 
{
n
a
m
e
s
:
?
}
 
r
e
s
o
l
v
e
d
 
t
o
 
{
:
?
}
,
 
u
n
l
i
k
e
 
t
h
e
i
r
 
n
a
m
e
s
"
,
 
 
 
 
 
 
 
 
 
 
 
 
r
e
s
o
l
v
e
d
.
t
y
p
e
s
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
s
t
d
:
:
b
o
r
r
o
w
:
:
C
o
w
:
:
B
o
r
r
o
w
e
d
(
&
r
e
s
o
l
v
e
d
.
t
y
p
e
s
)
 
 
 
 
}
 
 
 
 
/
/
/
 
N
u
m
b
e
r
 
o
f
 
W
e
a
p
o
n
T
y
p
e
 
g
l
o
b
a
l
8
8
7
5
6
C
 
a
l
l
o
c
a
t
i
o
n
 
s
l
o
t
s
,
 
i
n
c
l
u
d
i
n
g
 
r
e
f
u
s
e
d
 
 
 
 
/
/
/
 
a
m
b
i
g
u
o
u
s
 
s
l
o
t
s
.
 
C
o
n
s
u
m
e
r
s
 
m
u
s
t
 
p
r
e
s
e
r
v
e
 
t
h
e
s
e
 
p
o
s
i
t
i
o
n
s
 
f
o
r
 
A
c
t
i
o
n
4
2
.
 
 
 
 
p
u
b
 
f
n
 
w
e
a
p
o
n
_
a
r
r
a
y
_
l
e
n
(
&
s
e
l
f
)
 
-
>
 
u
s
i
z
e
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
w
e
a
p
o
n
_
a
r
r
a
y
.
l
e
n
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
W
e
a
p
o
n
T
y
p
e
 
g
l
o
b
a
l
8
8
7
5
6
C
'
s
 
a
l
l
o
c
a
t
i
o
n
 
i
n
d
e
x
,
 
u
s
e
d
 
b
y
 
A
c
t
i
o
n
4
2
 
a
t
 
 
 
 
/
/
/
 
6
E
2
3
9
0
.
 
N
e
g
a
t
i
v
e
/
o
u
t
-
o
f
-
r
a
n
g
e
 
i
n
d
i
c
e
s
 
a
n
d
 
a
m
b
i
g
u
o
u
s
 
t
r
u
n
c
a
t
e
d
 
 
 
 
/
/
/
 
W
e
a
p
o
n
/
W
a
r
h
e
a
d
 
n
a
m
e
s
 
r
e
f
u
s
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
a
t
h
e
r
 
t
h
a
n
 
s
e
l
e
c
t
i
n
g
 
a
n
 
a
l
i
a
s
.
 
 
 
 
p
u
b
 
f
n
 
w
e
a
p
o
n
_
b
y
_
a
r
r
a
y
_
i
n
d
e
x
(
&
s
e
l
f
,
 
i
n
d
e
x
:
 
i
3
2
)
 
-
>
 
O
p
t
i
o
n
<
&
W
e
a
p
o
n
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
(
n
a
m
e
,
 
u
n
a
m
b
i
g
u
o
u
s
)
 
=
 
s
e
l
f
.
w
e
a
p
o
n
_
a
r
r
a
y
.
g
e
t
(
u
s
i
z
e
:
:
t
r
y
_
f
r
o
m
(
i
n
d
e
x
)
.
o
k
(
)
?
)
?
;
 
 
 
 
 
 
 
 
u
n
a
m
b
i
g
u
o
u
s
.
t
h
e
n
(
|
|
 
s
e
l
f
.
w
e
a
p
o
n
(
n
a
m
e
)
)
.
f
l
a
t
t
e
n
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
L
o
o
k
 
u
p
 
a
 
w
a
r
h
e
a
d
 
b
y
 
I
D
 
(
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
,
 
g
a
m
e
m
d
 
p
a
r
i
t
y
)
.
 
 
 
 
p
u
b
 
f
n
 
w
a
r
h
e
a
d
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
W
a
r
h
e
a
d
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
w
a
r
h
e
a
d
_
h
a
n
d
l
e
(
i
d
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
a
n
d
l
e
|
 
s
e
l
f
.
w
a
r
h
e
a
d
_
b
y
_
h
a
n
d
l
e
(
h
a
n
d
l
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
h
a
n
d
l
e
 
o
f
 
t
h
e
 
w
a
r
h
e
a
d
 
[
`
S
e
l
f
:
:
w
a
r
h
e
a
d
`
]
 
a
n
s
w
e
r
s
 
f
o
r
 
`
i
d
`
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
w
a
r
h
e
a
d
_
h
a
n
d
l
e
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
W
a
r
h
e
a
d
H
a
n
d
l
e
>
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
o
o
k
u
p
_
c
i
(
&
s
e
l
f
.
w
a
r
h
e
a
d
s
,
 
i
d
)
.
c
o
p
i
e
d
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
w
a
r
h
e
a
d
 
`
h
a
n
d
l
e
`
 
n
a
m
e
s
 
i
n
 
t
h
i
s
 
s
e
t
,
 
w
h
i
c
h
 
m
a
d
e
 
i
t
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
w
a
r
h
e
a
d
_
b
y
_
h
a
n
d
l
e
(
&
s
e
l
f
,
 
h
a
n
d
l
e
:
 
W
a
r
h
e
a
d
H
a
n
d
l
e
)
 
-
>
 
&
W
a
r
h
e
a
d
T
y
p
e
 
{
 
 
 
 
 
 
 
 
&
s
e
l
f
.
w
a
r
h
e
a
d
_
t
y
p
e
s
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
w
a
r
h
e
a
d
 
[
`
S
e
l
f
:
:
w
a
r
h
e
a
d
`
]
 
a
n
s
w
e
r
s
 
f
o
r
 
`
i
d
`
,
 
t
o
 
r
e
w
r
i
t
e
.
 
I
t
s
 
 
 
 
/
/
/
 
h
a
n
d
l
e
 
s
t
a
y
s
 
t
h
e
 
s
a
m
e
,
 
s
o
 
t
h
e
 
w
e
a
p
o
n
s
'
 
r
e
s
o
l
v
e
d
 
p
a
r
t
s
 
s
t
a
y
 
c
u
r
r
e
n
t
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
w
a
r
h
e
a
d
_
m
u
t
(
&
m
u
t
 
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
m
u
t
 
W
a
r
h
e
a
d
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
h
a
n
d
l
e
 
=
 
s
e
l
f
.
w
a
r
h
e
a
d
_
h
a
n
d
l
e
(
i
d
)
?
;
 
 
 
 
 
 
 
 
S
o
m
e
(
&
m
u
t
 
s
e
l
f
.
w
a
r
h
e
a
d
_
t
y
p
e
s
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
)
 
 
 
 
}
 
 
 
 
/
/
/
 
[
`
S
e
l
f
:
:
w
a
r
h
e
a
d
`
]
 
o
f
 
`
w
e
a
p
o
n
`
'
s
 
`
W
a
r
h
e
a
d
=
`
,
 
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
 
h
a
n
d
l
e
 
t
h
i
s
 
 
 
 
/
/
/
 
s
e
t
 
r
e
s
o
l
v
e
d
 
w
h
e
n
 
i
t
 
h
o
l
d
s
 
`
w
e
a
p
o
n
`
;
 
d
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
 
t
h
e
 
h
a
n
d
l
e
 
 
 
 
/
/
/
 
w
i
t
h
 
t
h
e
 
n
a
m
e
'
s
.
 
 
 
 
#
[
i
n
l
i
n
e
]
 
 
 
 
p
u
b
 
f
n
 
w
e
a
p
o
n
_
w
a
r
h
e
a
d
(
&
s
e
l
f
,
 
w
e
a
p
o
n
:
 
&
W
e
a
p
o
n
T
y
p
e
)
 
-
>
 
O
p
t
i
o
n
<
&
W
a
r
h
e
a
d
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
p
a
r
t
s
 
=
 
w
e
a
p
o
n
.
p
a
r
t
s
(
)
;
 
 
 
 
 
 
 
 
i
f
 
p
a
r
t
s
.
r
u
l
e
s
_
s
e
r
i
a
l
 
!
=
 
s
e
l
f
.
s
e
r
i
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
w
e
a
p
o
n
.
w
a
r
h
e
a
d
.
a
s
_
d
e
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
i
d
|
 
s
e
l
f
.
w
a
r
h
e
a
d
(
i
d
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
d
e
b
u
g
_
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
u
t
i
l
:
:
d
e
b
u
g
_
c
h
e
c
k
s
:
:
l
i
v
e
_
r
e
a
d
_
c
h
e
c
k
_
e
n
a
b
l
e
d
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
p
a
r
t
s
.
w
a
r
h
e
a
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
=
=
 
w
e
a
p
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
w
a
r
h
e
a
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
d
e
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
i
d
|
 
s
e
l
f
.
w
a
r
h
e
a
d
_
h
a
n
d
l
e
(
i
d
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
w
e
a
p
o
n
 
{
:
?
}
 
r
e
s
o
l
v
e
d
 
i
t
s
 
w
a
r
h
e
a
d
 
t
o
 
{
:
?
}
,
 
u
n
l
i
k
e
 
i
t
s
 
n
a
m
e
"
,
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
t
s
.
w
a
r
h
e
a
d
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
p
a
r
t
s
.
w
a
r
h
e
a
d
.
m
a
p
(
|
h
a
n
d
l
e
|
 
s
e
l
f
.
w
a
r
h
e
a
d
_
b
y
_
h
a
n
d
l
e
(
h
a
n
d
l
e
)
)
 
 
 
 
}
}
i
m
p
l
 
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
/
 
L
o
o
k
 
u
p
 
a
 
p
r
o
j
e
c
t
i
l
e
 
b
y
 
I
D
 
(
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
,
 
g
a
m
e
m
d
 
p
a
r
i
t
y
)
.
 
 
 
 
p
u
b
 
f
n
 
p
r
o
j
e
c
t
i
l
e
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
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
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
_
h
a
n
d
l
e
(
i
d
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
a
n
d
l
e
|
 
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
_
b
y
_
h
a
n
d
l
e
(
h
a
n
d
l
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
h
a
n
d
l
e
 
o
f
 
t
h
e
 
p
r
o
j
e
c
t
i
l
e
 
[
`
S
e
l
f
:
:
p
r
o
j
e
c
t
i
l
e
`
]
 
a
n
s
w
e
r
s
 
f
o
r
 
`
i
d
`
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
p
r
o
j
e
c
t
i
l
e
_
h
a
n
d
l
e
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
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
H
a
n
d
l
e
>
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
o
o
k
u
p
_
c
i
(
&
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
s
,
 
i
d
)
.
c
o
p
i
e
d
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
p
r
o
j
e
c
t
i
l
e
 
`
h
a
n
d
l
e
`
 
n
a
m
e
s
 
i
n
 
t
h
i
s
 
s
e
t
,
 
w
h
i
c
h
 
m
a
d
e
 
i
t
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
p
r
o
j
e
c
t
i
l
e
_
b
y
_
h
a
n
d
l
e
(
&
s
e
l
f
,
 
h
a
n
d
l
e
:
 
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
H
a
n
d
l
e
)
 
-
>
 
&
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
T
y
p
e
 
{
 
 
 
 
 
 
 
 
&
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
s
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
p
r
o
j
e
c
t
i
l
e
 
[
`
S
e
l
f
:
:
p
r
o
j
e
c
t
i
l
e
`
]
 
a
n
s
w
e
r
s
 
f
o
r
 
`
i
d
`
,
 
t
o
 
r
e
w
r
i
t
e
.
 
I
t
s
 
 
 
 
/
/
/
 
h
a
n
d
l
e
 
s
t
a
y
s
 
t
h
e
 
s
a
m
e
,
 
s
o
 
t
h
e
 
w
e
a
p
o
n
s
'
 
r
e
s
o
l
v
e
d
 
p
a
r
t
s
 
s
t
a
y
 
c
u
r
r
e
n
t
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
p
r
o
j
e
c
t
i
l
e
_
m
u
t
(
&
m
u
t
 
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
m
u
t
 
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
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
h
a
n
d
l
e
 
=
 
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
_
h
a
n
d
l
e
(
i
d
)
?
;
 
 
 
 
 
 
 
 
S
o
m
e
(
&
m
u
t
 
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
s
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
)
 
 
 
 
}
 
 
 
 
/
/
/
 
[
`
S
e
l
f
:
:
p
r
o
j
e
c
t
i
l
e
`
]
 
o
f
 
`
w
e
a
p
o
n
`
'
s
 
`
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
`
,
 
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
 
h
a
n
d
l
e
 
 
 
 
/
/
/
 
t
h
i
s
 
s
e
t
 
r
e
s
o
l
v
e
d
 
w
h
e
n
 
i
t
 
h
o
l
d
s
 
`
w
e
a
p
o
n
`
;
 
d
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
 
t
h
e
 
 
 
 
/
/
/
 
h
a
n
d
l
e
 
w
i
t
h
 
t
h
e
 
n
a
m
e
'
s
.
 
 
 
 
#
[
i
n
l
i
n
e
]
 
 
 
 
p
u
b
 
f
n
 
w
e
a
p
o
n
_
p
r
o
j
e
c
t
i
l
e
(
&
s
e
l
f
,
 
w
e
a
p
o
n
:
 
&
W
e
a
p
o
n
T
y
p
e
)
 
-
>
 
O
p
t
i
o
n
<
&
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
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
p
a
r
t
s
 
=
 
w
e
a
p
o
n
.
p
a
r
t
s
(
)
;
 
 
 
 
 
 
 
 
i
f
 
p
a
r
t
s
.
r
u
l
e
s
_
s
e
r
i
a
l
 
!
=
 
s
e
l
f
.
s
e
r
i
a
l
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
w
e
a
p
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
r
o
j
e
c
t
i
l
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
d
e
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
i
d
|
 
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
(
i
d
)
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
d
e
b
u
g
_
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
u
t
i
l
:
:
d
e
b
u
g
_
c
h
e
c
k
s
:
:
l
i
v
e
_
r
e
a
d
_
c
h
e
c
k
_
e
n
a
b
l
e
d
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
|
|
 
p
a
r
t
s
.
p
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
=
 
w
e
a
p
o
n
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
p
r
o
j
e
c
t
i
l
e
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
d
e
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
i
d
|
 
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
_
h
a
n
d
l
e
(
i
d
)
)
,
 
 
 
 
 
 
 
 
 
 
 
 
"
w
e
a
p
o
n
 
{
:
?
}
 
r
e
s
o
l
v
e
d
 
i
t
s
 
p
r
o
j
e
c
t
i
l
e
 
t
o
 
{
:
?
}
,
 
u
n
l
i
k
e
 
i
t
s
 
n
a
m
e
"
,
 
 
 
 
 
 
 
 
 
 
 
 
w
e
a
p
o
n
.
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
p
a
r
t
s
.
p
r
o
j
e
c
t
i
l
e
 
 
 
 
 
 
 
 
)
;
 
 
 
 
 
 
 
 
p
a
r
t
s
 
 
 
 
 
 
 
 
 
 
 
 
.
p
r
o
j
e
c
t
i
l
e
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
a
n
d
l
e
|
 
&
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
s
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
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
e
d
 
p
r
o
j
e
c
t
i
l
e
 
t
y
p
e
s
,
 
i
n
c
l
u
d
i
n
g
 
t
h
e
i
r
 
r
e
t
a
i
n
e
d
 
a
n
i
m
a
t
i
o
n
 
r
e
f
e
r
e
n
c
e
s
.
 
 
 
 
p
u
b
 
f
n
 
p
r
o
j
e
c
t
i
l
e
s
_
i
t
e
r
(
&
s
e
l
f
)
 
-
>
 
i
m
p
l
 
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
&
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
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
u
e
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
a
n
d
l
e
|
 
&
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
s
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
)
 
 
 
 
}
 
 
 
 
/
/
/
 
E
v
e
r
y
 
p
r
o
j
e
c
t
i
l
e
 
w
i
t
h
 
i
t
s
 
I
D
,
 
i
n
 
t
h
e
 
I
D
 
m
a
p
'
s
 
o
r
d
e
r
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
p
r
o
j
e
c
t
i
l
e
_
e
n
t
r
i
e
s
(
&
s
e
l
f
)
 
-
>
 
i
m
p
l
 
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
(
&
S
t
r
i
n
g
,
 
&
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
T
y
p
e
)
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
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
(
i
d
,
 
h
a
n
d
l
e
)
|
 
(
i
d
,
 
&
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
_
t
y
p
e
s
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
D
e
t
e
r
m
i
n
i
s
t
i
c
 
h
a
s
h
 
o
f
 
t
h
e
 
p
r
o
c
e
s
s
e
d
 
s
o
u
r
c
e
 
I
N
I
 
t
h
i
s
 
R
u
l
e
S
e
t
 
w
a
s
 
b
u
i
l
t
 
f
r
o
m
 
 
 
 
/
/
/
 
(
R
U
L
E
S
M
D
,
 
o
p
t
i
o
n
a
l
 
L
A
N
G
R
U
L
E
,
 
s
e
l
e
c
t
e
d
 
m
o
d
e
,
 
t
h
e
n
 
t
h
e
 
m
a
p
'
s
 
r
u
l
e
s
-
s
h
a
p
e
d
 
 
 
 
/
/
/
 
p
a
s
s
)
.
 
S
t
a
m
p
e
d
 
i
n
t
o
 
 
 
 
/
/
/
 
d
i
a
g
n
o
s
t
i
c
-
l
o
g
/
s
n
a
p
s
h
o
t
 
h
e
a
d
e
r
s
 
s
o
 
p
l
a
y
b
a
c
k
 
c
a
n
 
d
e
t
e
c
t
 
a
 
m
i
s
m
a
t
c
h
e
d
 
r
u
l
e
s
 
s
e
t
 
—
 
 
 
 
/
/
/
 
s
e
n
s
i
t
i
v
e
 
t
o
 
s
c
a
l
a
r
 
v
a
l
u
e
 
o
v
e
r
r
i
d
e
s
,
 
n
o
t
 
j
u
s
t
 
t
h
e
 
t
y
p
e
-
r
e
g
i
s
t
r
y
 
l
i
s
t
s
.
 
 
 
 
p
u
b
 
f
n
 
s
o
u
r
c
e
_
i
n
i
_
h
a
s
h
(
&
s
e
l
f
)
 
-
>
 
u
6
4
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
s
o
u
r
c
e
_
i
n
i
_
h
a
s
h
 
 
 
 
}
 
 
 
 
/
/
/
 
W
h
e
t
h
e
r
 
A
r
e
s
 
p
l
a
y
s
 
i
n
 
t
h
i
s
 
g
a
m
e
:
 
i
t
s
 
R
u
l
e
s
 
l
a
y
e
r
s
 
o
r
 
m
a
p
 
h
o
l
d
 
a
n
 
A
r
e
s
 
 
 
 
/
/
/
 
k
e
y
,
 
o
r
 
t
h
e
 
g
a
m
e
 
s
h
i
p
s
 
`
a
r
e
s
.
m
i
x
`
 
(
`
r
u
l
e
s
:
:
a
r
e
s
_
s
w
i
t
c
h
`
)
.
 
S
i
m
 
a
n
d
 
 
 
 
/
/
/
 
p
r
e
s
e
n
t
a
t
i
o
n
 
r
e
a
d
 
t
h
i
s
 
o
n
e
 
a
n
s
w
e
r
,
 
i
n
 
e
v
e
r
y
 
b
u
i
l
d
.
 
 
 
 
#
[
i
n
l
i
n
e
]
 
 
 
 
p
u
b
 
f
n
 
a
r
e
s
(
&
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
a
r
e
s
 
 
 
 
}
 
 
 
 
/
/
/
 
V
E
R
A
:
 
w
h
e
t
h
e
r
 
t
h
e
 
p
l
a
y
e
r
'
s
 
A
r
e
s
 
s
e
t
t
i
n
g
 
O
f
f
 
i
s
 
w
h
a
t
 
k
e
e
p
s
 
A
r
e
s
 
f
r
o
m
 
 
 
 
/
/
/
 
p
l
a
y
i
n
g
 
i
n
 
t
h
i
s
 
g
a
m
e
:
 
i
t
s
 
R
u
l
e
s
 
l
a
y
e
r
s
 
o
r
 
m
a
p
 
h
o
l
d
 
a
 
k
e
y
 
t
h
a
t
 
t
u
r
n
s
 
 
 
 
/
/
/
 
A
r
e
s
 
o
n
 
f
o
r
 
a
 
p
l
a
y
e
r
 
s
e
t
 
t
o
 
A
u
t
o
 
(
`
a
r
e
s
_
s
w
i
t
c
h
:
:
A
r
e
s
I
n
p
u
t
s
:
:
k
e
p
t
_
o
f
f
`
)
.
 
 
 
 
/
/
/
 
T
h
e
i
r
 
g
a
m
e
s
 
a
r
e
 
n
o
t
 
t
h
e
 
s
a
m
e
 
g
a
m
e
,
 
w
h
i
c
h
 
a
 
r
e
f
u
s
e
d
 
n
e
t
w
o
r
k
 
s
t
a
r
t
 
s
a
y
s
.
 
 
 
 
p
u
b
 
f
n
 
a
r
e
s
_
k
e
p
t
_
o
f
f
(
&
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
a
r
e
s
_
k
e
p
t
_
o
f
f
 
 
 
 
}
 
 
 
 
/
/
/
 
W
h
e
t
h
e
r
 
P
h
o
b
o
s
 
p
l
a
y
s
 
i
n
 
t
h
i
s
 
g
a
m
e
:
 
i
t
s
 
R
u
l
e
s
 
l
a
y
e
r
s
 
o
r
 
m
a
p
 
h
o
l
d
 
a
 
k
e
y
 
 
 
 
/
/
/
 
o
f
 
a
 
P
h
o
b
o
s
 
p
i
e
c
e
 
t
h
a
t
 
r
u
n
s
 
i
n
 
e
v
e
r
y
 
b
u
i
l
d
,
 
o
r
 
t
h
e
 
b
u
i
l
d
 
h
a
s
 
t
h
e
 
 
 
 
/
/
/
 
`
p
h
o
b
o
s
`
 
f
e
a
t
u
r
e
 
(
`
r
u
l
e
s
:
:
p
h
o
b
o
s
_
s
w
i
t
c
h
`
)
.
 
S
i
m
 
a
n
d
 
p
r
e
s
e
n
t
a
t
i
o
n
 
r
e
a
d
 
 
 
 
/
/
/
 
t
h
i
s
 
o
n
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
i
n
l
i
n
e
]
 
 
 
 
p
u
b
 
f
n
 
p
h
o
b
o
s
(
&
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
h
o
b
o
s
 
 
 
 
}
 
 
 
 
/
/
/
 
V
E
R
A
:
 
w
h
e
t
h
e
r
 
t
h
i
s
 
g
a
m
e
 
p
l
a
y
s
 
R
A
2
 
M
o
d
e
 
(
d
o
c
s
/
r
a
2
-
m
o
d
e
.
m
d
)
:
 
o
r
i
g
i
n
a
l
 
 
 
 
/
/
/
 
R
e
d
 
A
l
e
r
t
 
2
'
s
 
r
u
l
e
s
 
w
h
e
r
e
 
t
h
e
y
 
d
i
f
f
e
r
 
f
r
o
m
 
Y
u
r
i
'
s
 
R
e
v
e
n
g
e
.
 
S
i
m
 
a
n
d
 
 
 
 
/
/
/
 
r
u
l
e
s
 
r
e
a
d
 
t
h
i
s
 
o
n
e
 
a
n
s
w
e
r
;
 
a
p
p
,
 
a
s
s
e
t
 
a
n
d
 
I
N
I
-
r
o
o
t
 
c
o
d
e
 
r
e
a
d
 
t
h
e
 
 
 
 
/
/
/
 
l
a
u
n
c
h
'
s
 
c
h
o
i
c
e
 
(
`
u
t
i
l
:
:
r
a
2
_
l
a
u
n
c
h
`
)
 
i
t
 
c
o
m
e
s
 
f
r
o
m
.
 
 
 
 
#
[
i
n
l
i
n
e
]
 
 
 
 
p
u
b
 
f
n
 
r
a
2
(
&
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
a
2
 
 
 
 
}
 
 
 
 
/
/
/
 
W
h
e
t
h
e
r
 
t
h
i
s
 
g
a
m
e
'
s
 
R
u
l
e
s
 
w
e
r
e
 
r
e
a
d
 
t
h
e
 
A
r
e
s
 
w
a
y
 
 
 
 
/
/
/
 
(
`
a
r
e
s
_
s
w
i
t
c
h
:
:
a
r
e
s
_
w
a
y
`
)
.
 
T
h
e
 
g
a
m
e
'
s
 
r
e
a
d
e
r
s
 
a
f
t
e
r
 
t
h
e
 
p
r
o
j
e
c
t
i
o
n
 
(
i
t
s
 
 
 
 
/
/
/
 
f
i
x
e
d
 
A
R
T
,
 
t
h
e
 
a
s
s
e
t
 
c
l
o
s
u
r
e
s
)
 
o
p
e
n
 
t
h
e
 
s
a
m
e
 
m
o
d
e
 
w
i
t
h
 
 
 
 
/
/
/
 
`
a
r
e
s
_
s
w
i
t
c
h
:
:
r
e
a
d
_
a
r
e
s
_
w
a
y
`
.
 
 
 
 
p
u
b
 
f
n
 
r
e
a
d
s
_
a
r
e
s
_
w
a
y
(
&
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
a
d
s
_
a
r
e
s
_
w
a
y
    }

    /// VERA's own switches, read from the `[VERA]` section of the rules
    /// (`rules::vera_features`). The simulation reads the one it needs.
    #[inline]
    pub fn vera_features(&self) -> &crate::rules::vera_features::VeraFeatures {
        &self.vera_features
    }

    /// Whether the path batch's shared goal field plays in this game: the
    /// rules' `[VERA] SharedGoalField=` key, off with retail data.
    #[inline]
    pub fn shared_goal_field(&self) -> bool {
        self.vera_features.shared_goal_field
 
 
 
 
}
 
 
 
 
/
/
/
 
W
h
e
t
h
e
r
 
t
h
e
 
c
o
d
e
 
t
h
a
t
 
n
e
e
d
s
 
A
r
e
s
'
 
o
w
n
 
R
u
l
e
s
 
t
a
k
e
s
 
i
t
s
 
A
r
e
s
 
f
o
r
m
 
i
n
 
t
h
i
s
 
 
 
 
/
/
/
 
g
a
m
e
:
 
t
h
e
 
s
u
p
e
r
w
e
a
p
o
n
s
,
 
p
r
o
d
u
c
t
i
o
n
,
 
p
o
w
e
r
 
a
n
d
 
m
o
n
e
y
.
 
T
h
e
i
r
 
A
r
e
s
 
a
r
m
s
 
 
 
 
/
/
/
 
r
e
a
d
 
d
a
t
a
 
o
n
l
y
 
R
u
l
e
s
 
r
e
a
d
 
t
h
e
 
A
r
e
s
 
w
a
y
 
h
o
l
d
 
(
t
h
e
 
S
W
T
y
p
e
E
x
t
 
m
e
t
a
d
a
t
a
 
 
 
 
/
/
/
 
a
n
d
 
h
a
n
d
l
e
r
 
k
i
n
d
s
,
 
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
E
x
t
,
 
t
h
e
 
f
a
c
t
o
r
y
 
o
w
n
e
r
s
,
 
t
h
e
 
g
e
n
e
r
i
c
 
 
 
 
/
/
/
 
p
r
e
r
e
q
u
i
s
i
t
e
s
,
 
a
 
H
o
u
s
e
 
t
y
p
e
'
s
 
p
o
w
e
r
 
p
l
a
n
t
s
)
,
 
a
n
d
 
a
 
s
t
o
c
k
 
a
r
m
 
c
a
n
 
 
 
 
/
/
/
 
m
i
s
r
e
a
d
 
s
u
c
h
 
d
a
t
a
 
(
a
 
h
a
n
d
l
e
r
 
t
y
p
e
'
s
 
a
b
s
e
n
t
 
P
r
e
D
e
p
e
n
d
e
n
t
)
.
 
S
o
 
t
h
e
y
 
 
 
 
/
/
/
 
f
o
l
l
o
w
 
h
o
w
 
t
h
e
 
R
u
l
e
s
 
w
e
r
e
 
r
e
a
d
,
 
n
o
t
 
[
`
S
e
l
f
:
:
a
r
e
s
`
]
 
a
l
o
n
e
.
 
A
 
g
a
m
e
 
A
r
e
s
 
 
 
 
/
/
/
 
t
u
r
n
e
d
 
o
n
 
i
n
 
b
y
 
i
t
s
 
k
e
y
s
,
 
r
e
a
d
 
t
h
e
 
s
t
o
c
k
 
w
a
y
,
 
k
e
e
p
s
 
t
h
e
 
s
t
o
c
k
 
f
o
r
m
 
o
f
 
 
 
 
/
/
/
 
t
h
e
s
e
 
u
n
t
i
l
 
l
o
a
d
i
n
g
 
r
e
a
d
s
 
i
t
s
 
R
u
l
e
s
 
t
h
e
 
A
r
e
s
 
w
a
y
.
 
 
 
 
p
u
b
 
f
n
 
a
r
e
s
_
f
o
r
m
(
&
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
r
e
a
d
s
_
a
r
e
s
_
w
a
y
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
o
n
e
 
r
e
t
a
i
n
e
d
 
p
a
l
e
t
t
e
 
r
e
q
u
e
s
t
.
 
A
r
e
s
7
1
5
8
5
7
-
>
7
1
5
8
7
6
 
r
e
m
o
v
e
s
 
 
 
 
/
/
/
 
o
n
l
y
 
t
h
e
 
o
r
i
g
i
n
a
l
 
s
u
c
c
e
s
s
f
u
l
-
g
r
o
u
p
 
l
i
m
i
t
:
 
a
 
s
u
p
p
l
i
e
d
 
r
e
q
u
e
s
t
 
r
e
s
o
l
v
e
s
 
 
 
 
/
/
/
 
i
t
s
 
o
w
n
 
f
i
l
e
;
 
a
 
f
a
i
l
e
d
 
f
i
l
e
 
n
e
v
e
r
 
i
n
h
e
r
i
t
s
 
a
n
o
t
h
e
r
 
t
y
p
e
'
s
 
g
r
o
u
p
.
 
 
 
 
/
/
/
 
W
i
t
h
o
u
t
 
A
r
e
s
,
 
r
e
t
a
i
n
 
t
h
e
 
o
r
i
g
i
n
a
l
 
o
n
e
-
s
u
c
c
e
s
s
f
u
l
-
g
r
o
u
p
 
c
o
m
p
a
t
i
b
i
l
i
t
y
 
 
 
 
/
/
/
 
p
o
l
i
c
y
 
a
n
d
 
a
d
m
i
t
 
a
 
s
u
p
p
l
i
e
d
 
r
e
q
u
e
s
t
 
o
n
l
y
 
i
f
 
i
t
 
m
a
t
c
h
e
s
 
t
h
a
t
 
g
r
o
u
p
.
 
 
 
 
/
/
/
 
N
o
n
e
 
s
e
l
e
c
t
s
 
t
h
e
 
s
i
n
g
l
e
t
o
n
 
f
o
r
 
t
h
e
 
o
r
i
g
i
n
a
l
 
e
f
f
e
c
t
/
l
e
g
a
c
y
 
c
o
n
s
u
m
e
r
s
.
 
 
 
 
/
/
/
 
T
h
i
s
 
i
s
 
t
h
e
 
s
o
l
e
 
r
e
s
o
u
r
c
e
 
l
o
o
k
u
p
/
d
e
c
o
d
e
r
 
u
s
e
d
 
b
y
 
c
o
r
e
 
a
n
d
 
c
l
i
e
n
t
.
 
 
 
 
p
u
b
 
f
n
 
l
o
a
d
_
e
x
t
r
a
_
b
u
i
l
d
i
n
g
_
p
a
l
e
t
t
e
<
'
a
>
(
 
 
 
 
 
 
 
 
&
'
a
 
s
e
l
f
,
 
 
 
 
 
 
 
 
a
s
s
e
t
s
:
 
&
c
r
a
t
e
:
:
a
s
s
e
t
s
:
:
a
s
s
e
t
_
m
a
n
a
g
e
r
:
:
A
s
s
e
t
M
a
n
a
g
e
r
,
 
 
 
 
 
 
 
 
t
h
e
a
t
e
r
_
e
x
t
:
 
&
s
t
r
,
 
 
 
 
 
 
 
 
r
e
q
u
e
s
t
e
d
_
n
a
m
e
:
 
O
p
t
i
o
n
<
&
'
a
 
s
t
r
>
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
(
&
'
a
 
s
t
r
,
 
c
r
a
t
e
:
:
a
s
s
e
t
s
:
:
p
a
l
_
f
i
l
e
:
:
P
a
l
e
t
t
e
)
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
l
o
a
d
 
=
 
|
n
a
m
e
:
 
&
'
a
 
s
t
r
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
l
e
t
 
d
a
t
a
 
=
 
a
s
s
e
t
s
.
g
e
t
_
r
e
f
(
&
f
o
r
m
a
t
!
(
"
{
n
a
m
e
}
{
t
h
e
a
t
e
r
_
e
x
t
}
.
p
a
l
"
)
)
?
;
 
 
 
 
 
 
 
 
 
 
 
 
c
r
a
t
e
:
:
a
s
s
e
t
s
:
:
p
a
l
_
f
i
l
e
:
:
P
a
l
e
t
t
e
:
:
f
r
o
m
_
b
y
t
e
s
(
d
a
t
a
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
o
k
(
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
p
a
l
e
t
t
e
|
 
(
n
a
m
e
,
 
p
a
l
e
t
t
e
)
)
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
i
f
 
s
e
l
f
.
a
r
e
s
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
l
e
t
 
S
o
m
e
(
n
a
m
e
)
 
=
 
r
e
q
u
e
s
t
e
d
_
n
a
m
e
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
l
o
a
d
(
n
a
m
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
l
e
t
 
s
e
l
e
c
t
e
d
 
=
 
s
e
l
f
 
 
 
 
 
 
 
 
 
 
 
 
.
o
b
j
e
c
t
_
l
i
s
t
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
f
i
n
d
_
m
a
p
(
|
o
b
j
e
c
t
|
 
l
o
a
d
(
o
b
j
e
c
t
.
c
u
s
t
o
m
_
p
a
l
e
t
t
e
_
n
a
m
e
(
)
?
)
)
;
 
 
 
 
 
 
 
 
i
f
 
r
e
q
u
e
s
t
e
d
_
n
a
m
e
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
n
a
m
e
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
e
c
t
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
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
n
o
n
e
_
o
r
(
|
(
l
o
a
d
e
d
,
 
_
)
|
 
!
n
a
m
e
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
l
o
a
d
e
d
)
)
 
 
 
 
 
 
 
 
}
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
N
o
n
e
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
s
e
l
e
c
t
e
d
 
 
 
 
}
 
 
 
 
/
/
/
 
T
e
c
h
n
o
7
0
5
D
7
0
 
r
e
a
d
s
 
t
h
i
s
 
t
y
p
e
'
s
 
a
c
t
u
a
l
 
D
F
0
 
g
r
o
u
p
,
 
n
o
t
 
D
D
0
 
t
e
x
t
 
o
r
 
 
 
 
/
/
/
 
a
n
o
t
h
e
r
 
t
y
p
e
'
s
 
s
u
c
c
e
s
s
.
 
T
h
e
 
i
m
m
u
t
a
b
l
e
 
a
s
s
e
t
 
o
w
n
e
r
 
q
u
a
l
i
f
i
e
s
 
a
n
d
 
 
 
 
/
/
/
 
r
e
t
u
r
n
s
 
t
h
e
 
r
e
t
a
i
n
e
d
 
n
a
m
e
 
f
o
r
 
a
 
p
r
o
d
u
c
e
r
 
t
o
 
f
r
e
e
z
e
 
o
n
 
i
t
s
 
a
n
i
m
a
t
i
o
n
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
l
o
a
d
e
d
_
c
u
s
t
o
m
_
p
a
l
e
t
t
e
_
n
a
m
e
(
&
s
e
l
f
,
 
o
b
j
e
c
t
:
 
&
O
b
j
e
c
t
T
y
p
e
)
 
-
>
 
O
p
t
i
o
n
<
&
s
t
r
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
e
f
f
e
c
t
_
a
s
s
e
t
s
 
 
 
 
 
 
 
 
 
 
 
 
.
l
o
a
d
e
d
_
e
x
t
r
a
_
b
u
i
l
d
i
n
g
_
p
a
l
e
t
t
e
_
n
a
m
e
(
o
b
j
e
c
t
.
c
u
s
t
o
m
_
p
a
l
e
t
t
e
_
n
a
m
e
(
)
?
)
 
 
 
 
}
 
 
 
 
/
/
/
 
S
o
r
t
e
d
 
(
u
p
p
e
r
-
c
a
s
e
 
I
D
,
 
v
a
l
u
e
)
 
p
a
i
r
s
 
f
o
r
 
t
h
e
 
c
o
n
f
i
g
 
h
a
s
h
.
 
T
h
e
y
 
h
a
s
h
 
a
s
 
 
 
 
/
/
/
 
t
h
e
 
`
B
T
r
e
e
M
a
p
`
 
t
h
e
s
e
 
w
a
l
k
s
 
o
n
c
e
 
c
o
l
l
e
c
t
e
d
,
 
w
i
t
h
o
u
t
 
l
e
t
t
i
n
g
 
a
 
m
a
p
'
s
 
 
 
 
/
/
/
 
i
t
e
r
a
t
i
o
n
 
o
r
d
e
r
 
(
p
e
r
 
p
r
o
c
e
s
s
 
f
o
r
 
`
H
a
s
h
M
a
p
`
,
 
p
e
r
 
t
a
r
g
e
t
 
f
o
r
 
 
 
 
/
/
/
 
`
L
o
o
k
u
p
M
a
p
`
)
 
p
i
c
k
 
w
h
i
c
h
 
c
a
s
e
 
v
a
r
i
a
n
t
 
s
u
r
v
i
v
e
s
:
 
I
D
s
 
l
o
n
g
e
r
 
t
h
a
n
 
t
h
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
y
'
s
 
0
x
1
8
 
s
t
o
r
e
d
 
b
y
t
e
s
 
c
a
n
 
d
i
f
f
e
r
 
o
n
l
y
 
b
y
 
c
a
s
e
,
 
a
n
d
 
a
l
l
 
a
r
e
 
k
e
p
t
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
b
y
_
u
p
p
e
r
_
i
d
<
'
a
,
 
T
>
(
 
 
 
 
 
 
 
 
e
n
t
r
i
e
s
:
 
i
m
p
l
 
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
(
&
'
a
 
S
t
r
i
n
g
,
 
T
)
>
,
 
 
 
 
)
 
-
>
 
V
e
c
<
(
S
t
r
i
n
g
,
 
T
)
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
m
u
t
 
e
n
t
r
i
e
s
:
 
V
e
c
<
_
>
 
=
 
e
n
t
r
i
e
s
 
 
 
 
 
 
 
 
 
 
 
 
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
 
v
a
l
u
e
)
|
 
(
i
d
.
t
o
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
)
,
 
i
d
,
 
v
a
l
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
;
 
 
 
 
 
 
 
 
e
n
t
r
i
e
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
_
b
y
(
|
a
,
 
b
|
 
(
&
a
.
0
,
 
a
.
1
)
.
c
m
p
(
&
(
&
b
.
0
,
 
b
.
1
)
)
)
;
 
 
 
 
 
 
 
 
e
n
t
r
i
e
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
(
u
p
p
e
r
,
 
_
,
 
v
a
l
u
e
)
|
 
(
u
p
p
e
r
,
 
v
a
l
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
}
i
m
p
l
 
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
/
 
F
i
r
e
A
t
'
s
 
B
u
i
l
d
i
n
g
 
H
e
i
g
h
t
 
i
n
p
u
t
:
 
n
a
t
i
v
e
 
B
u
i
l
d
i
n
g
R
e
a
d
4
6
1
0
D
8
.
.
4
6
1
1
0
1
 
 
 
 
/
/
/
 
r
e
a
d
s
 
A
R
T
[
e
f
f
e
c
t
i
v
e
 
I
m
a
g
e
]
.
H
e
i
g
h
t
,
 
r
e
t
a
i
n
i
n
g
 
c
o
n
s
t
r
u
c
t
o
r
 
d
e
f
a
u
l
t
2
 
f
o
r
 
 
 
 
/
/
/
 
f
r
e
s
h
 
m
i
s
s
i
n
g
 
d
a
t
a
.
 
E
x
p
l
i
c
i
t
 
I
m
a
g
e
 
d
o
e
s
 
n
o
t
 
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
y
p
e
 
I
D
.
 
 
 
 
/
/
/
 
S
t
o
c
k
 
r
e
l
o
a
d
 
e
q
u
i
v
a
l
e
n
c
e
 
i
s
 
b
o
u
n
d
e
d
 
b
y
 
t
h
e
 
r
e
t
a
i
l
 
I
m
a
g
e
 
c
e
n
s
u
s
;
 
a
r
b
i
t
r
a
r
y
 
 
 
 
/
/
/
 
i
m
a
g
e
-
c
h
a
n
g
i
n
g
 
r
e
l
o
a
d
 
h
i
s
t
o
r
y
 
r
e
m
a
i
n
s
 
a
n
 
o
p
e
n
 
p
r
o
d
u
c
e
r
 
c
o
n
t
r
a
c
t
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
b
u
i
l
d
i
n
g
_
l
a
u
n
c
h
_
h
e
i
g
h
t
(
&
s
e
l
f
,
 
o
b
j
e
c
t
:
 
&
O
b
j
e
c
t
T
y
p
e
)
 
-
>
 
i
3
2
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
a
r
t
_
r
e
g
i
s
t
r
y
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
&
o
b
j
e
c
t
.
i
m
a
g
e
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
_
o
r
(
2
,
 
|
a
r
t
|
 
a
r
t
.
h
e
i
g
h
t
)
 
 
 
 
}
 
 
 
 
/
/
/
 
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
 
D
i
m
e
n
s
i
o
n
2
 
@
0
x
0
0
4
6
4
A
F
0
,
 
v
i
r
t
u
a
l
+
7
C
:
 
t
h
e
 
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
'
s
 
 
 
 
/
/
/
 
w
i
d
t
h
/
h
e
i
g
h
t
 
i
n
 
2
5
6
-
l
e
p
t
o
n
 
c
e
l
l
s
 
a
n
d
 
f
i
x
e
d
 
A
R
T
 
H
e
i
g
h
t
 
t
i
m
e
s
 
1
0
4
.
 
S
h
a
r
e
s
 
 
 
 
/
/
/
 
t
h
e
 
e
x
i
s
t
i
n
g
 
H
e
i
g
h
t
 
r
e
a
d
e
r
/
d
e
f
a
u
l
t
 
w
i
t
h
 
F
i
r
e
A
t
'
s
 
d
i
s
t
i
n
c
t
 
H
e
i
g
h
t
 
*
 
2
0
0
 
 
 
 
/
/
/
 
l
a
u
n
c
h
 
c
a
l
c
u
l
a
t
i
o
n
.
 
O
r
i
g
i
n
a
l
 
e
x
e
c
u
t
i
o
n
:
 
b
u
i
l
d
i
n
g
_
b
r
a
c
k
e
t
s
.
j
s
o
n
 
a
n
d
 
 
 
 
/
/
/
 
s
p
a
t
i
a
l
_
o
r
a
c
l
e
/
h
e
i
g
h
t
_
f
a
c
t
o
r
.
j
s
o
n
;
 
c
o
n
s
u
m
e
r
s
 
d
o
 
n
o
t
 
c
o
p
y
 
t
h
i
s
 
q
u
e
r
y
.
 
 
 
 
p
u
b
 
f
n
 
b
u
i
l
d
i
n
g
_
d
i
m
e
n
s
i
o
n
s
(
&
s
e
l
f
,
 
o
b
j
e
c
t
:
 
&
O
b
j
e
c
t
T
y
p
e
)
 
-
>
 
[
i
3
2
;
 
3
]
 
{
 
 
 
 
 
 
 
 
l
e
t
 
[
w
i
d
t
h
,
 
h
e
i
g
h
t
]
 
=
 
o
b
j
e
c
t
.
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
.
d
i
m
e
n
s
i
o
n
s
_
l
e
p
t
o
n
s
(
)
;
 
 
 
 
 
 
 
 
[
 
 
 
 
 
 
 
 
 
 
 
 
w
i
d
t
h
,
 
 
 
 
 
 
 
 
 
 
 
 
h
e
i
g
h
t
,
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
b
u
i
l
d
i
n
g
_
l
a
u
n
c
h
_
h
e
i
g
h
t
(
o
b
j
e
c
t
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
.
w
r
a
p
p
i
n
g
_
m
u
l
(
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
l
e
p
t
o
n
:
:
G
R
O
U
N
D
_
L
E
V
E
L
_
H
E
I
G
H
T
_
L
E
P
T
O
N
S
)
,
 
 
 
 
 
 
 
 
]
 
 
 
 
}
}
i
m
p
l
 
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
/
 
W
h
e
t
h
e
r
 
`
t
y
p
e
_
i
d
`
 
i
s
 
i
n
 
`
[
A
I
]
 
B
u
i
l
d
T
e
c
h
=
`
 
(
`
R
u
l
e
s
C
l
a
s
s
+
0
x
9
1
C
`
,
 
a
 
 
 
 
/
/
/
 
v
e
c
t
o
r
 
o
f
 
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
 
p
o
i
n
t
e
r
s
,
 
s
o
 
t
h
e
 
m
a
t
c
h
 
i
s
 
b
y
 
i
d
e
n
t
i
t
y
,
 
h
e
r
e
 
a
 
 
 
 
/
/
/
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
 
n
a
m
e
)
.
 
 
 
 
p
u
b
 
f
n
 
i
s
_
b
u
i
l
d
_
t
e
c
h
(
&
s
e
l
f
,
 
t
y
p
e
_
i
d
:
 
&
s
t
r
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
b
u
i
l
d
_
t
e
c
h
_
t
y
p
e
s
 
 
 
 
 
 
 
 
 
 
 
 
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
t
e
c
h
|
 
t
e
c
h
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
t
y
p
e
_
i
d
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
L
o
o
k
 
u
p
 
a
 
s
u
p
e
r
w
e
a
p
o
n
 
t
y
p
e
 
b
y
 
I
D
 
(
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
,
 
g
a
m
e
m
d
 
p
a
r
i
t
y
)
.
 
 
 
 
p
u
b
 
f
n
 
s
u
p
e
r
_
w
e
a
p
o
n
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
S
e
l
f
:
:
l
o
o
k
u
p
_
c
i
(
&
s
e
l
f
.
s
u
p
e
r
_
w
e
a
p
o
n
s
,
 
i
d
)
 
 
 
 
}
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
s
u
p
e
r
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
i
d
:
 
&
s
t
r
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
&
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
s
u
p
e
r
w
e
a
p
o
n
_
t
y
p
e
:
:
A
r
e
s
S
u
p
e
r
W
e
a
p
o
n
M
e
t
a
d
a
t
a
>
 
{
 
 
 
 
 
 
 
 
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
n
a
t
i
v
e
_
s
t
r
i
n
g
:
:
w
i
t
h
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
i
d
,
 
|
k
e
y
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
a
r
e
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
.
g
e
t
(
k
e
y
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
P
h
o
b
o
s
 
t
e
c
h
n
o
 
g
a
t
e
s
 
f
o
r
 
a
 
s
u
p
e
r
w
e
a
p
o
n
,
 
i
f
 
t
h
e
 
c
a
p
a
b
i
l
i
t
y
 
i
s
 
 
 
 
/
/
/
 
c
o
m
p
i
l
e
d
 
i
n
 
a
n
d
 
t
h
e
 
t
y
p
e
 
w
a
s
 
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
 
 
 
 
#
[
c
f
g
(
f
e
a
t
u
r
e
 
=
 
"
p
h
o
b
o
s
"
)
]
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
p
h
o
b
o
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
i
d
:
 
&
s
t
r
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
&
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
s
u
p
e
r
w
e
a
p
o
n
_
t
y
p
e
:
:
P
h
o
b
o
s
S
u
p
e
r
W
e
a
p
o
n
A
v
a
i
l
a
b
i
l
i
t
y
>
 
{
 
 
 
 
 
 
 
 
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
n
a
t
i
v
e
_
s
t
r
i
n
g
:
:
w
i
t
h
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
i
d
,
 
|
k
e
y
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
p
h
o
b
o
s
_
s
u
p
e
r
_
w
e
a
p
o
n
_
m
e
t
a
d
a
t
a
.
g
e
t
(
k
e
y
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
h
e
 
`
[
G
l
o
b
a
l
C
o
n
t
r
o
l
s
]
`
 
p
a
r
a
l
l
e
l
 
A
I
 
q
u
e
u
e
 
s
w
i
t
c
h
e
s
 
(
P
h
o
b
o
s
 
e
x
t
e
n
s
i
o
n
)
.
 
 
 
 
p
u
b
 
f
n
 
p
a
r
a
l
l
e
l
_
a
i
_
q
u
e
u
e
s
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
)
 
-
>
 
&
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
p
h
o
b
o
s
_
p
a
r
a
l
l
e
l
_
a
i
_
q
u
e
u
e
s
:
:
P
a
r
a
l
l
e
l
A
i
Q
u
e
u
e
R
u
l
e
s
 
{
 
 
 
 
 
 
 
 
&
s
e
l
f
.
p
a
r
a
l
l
e
l
_
a
i
_
q
u
e
u
e
s
 
 
 
 
}
 
 
 
 
/
/
/
 
W
h
e
t
h
e
r
 
t
h
e
 
P
h
o
b
o
s
 
p
a
r
a
l
l
e
l
 
A
I
 
q
u
e
u
e
 
h
o
o
k
s
 
a
c
t
 
i
n
 
t
h
i
s
 
g
a
m
e
:
 
P
h
o
b
o
s
 
 
 
 
/
/
/
 
p
l
a
y
s
 
(
[
`
S
e
l
f
:
:
p
h
o
b
o
s
`
]
)
 
a
n
d
 
A
r
e
s
'
 
`
A
l
l
o
w
P
a
r
a
l
l
e
l
A
I
Q
u
e
u
e
s
=
`
 
g
a
t
e
 
i
s
 
o
n
.
 
 
 
 
/
/
/
 
E
a
c
h
 
h
o
o
k
 
o
f
 
t
h
a
t
 
c
h
a
i
n
 
d
o
e
s
 
n
o
t
h
i
n
g
 
o
t
h
e
r
w
i
s
e
.
 
 
 
 
p
u
b
 
f
n
 
p
a
r
a
l
l
e
l
_
a
i
_
q
u
e
u
e
s
_
a
c
t
(
&
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
h
o
b
o
s
 
&
&
 
s
e
l
f
.
p
a
r
a
l
l
e
l
_
a
i
_
q
u
e
u
e
s
.
a
l
l
o
w
s
_
p
a
r
a
l
l
e
l
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
W
h
e
t
h
e
r
 
A
r
e
s
'
 
s
e
r
i
a
l
 
A
I
 
q
u
e
u
e
s
 
a
c
t
 
i
n
 
t
h
i
s
 
g
a
m
e
:
 
A
r
e
s
 
p
l
a
y
s
 
a
n
d
 
 
 
 
/
/
/
 
`
[
G
l
o
b
a
l
C
o
n
t
r
o
l
s
]
 
A
l
l
o
w
P
a
r
a
l
l
e
l
A
I
Q
u
e
u
e
s
=
n
o
`
.
 
A
r
e
s
 
t
h
e
n
 
l
e
t
s
 
o
n
e
 
 
 
 
/
/
/
 
f
a
c
t
o
r
y
 
b
u
i
l
d
i
n
g
 
p
e
r
 
c
a
t
e
g
o
r
y
 
s
t
a
r
t
 
p
r
o
d
u
c
t
i
o
n
 
a
t
 
a
 
t
i
m
e
 
 
 
 
/
/
/
 
(
`
B
u
i
l
d
i
n
g
C
l
a
s
s
_
U
p
d
a
t
e
_
F
a
c
t
o
r
y
`
,
 
h
o
o
k
 
`
0
x
4
5
0
2
F
4
`
,
 
A
r
e
s
.
d
l
l
 
 
 
 
/
/
/
 
`
1
0
0
2
4
E
0
0
`
)
.
 
T
h
e
 
o
n
e
 
k
e
y
 
k
e
e
p
s
 
i
t
 
a
p
a
r
t
 
f
r
o
m
 
t
h
e
 
P
h
o
b
o
s
 
h
o
o
k
s
 
 
 
 
/
/
/
 
(
[
`
S
e
l
f
:
:
p
a
r
a
l
l
e
l
_
a
i
_
q
u
e
u
e
s
_
a
c
t
`
]
)
,
 
s
o
 
t
h
e
 
t
w
o
 
s
h
a
r
e
 
t
h
e
 
h
o
u
s
e
'
s
 
s
l
o
t
s
.
 
 
 
 
p
u
b
 
f
n
 
s
e
r
i
a
l
_
a
i
_
q
u
e
u
e
s
_
a
c
t
(
&
s
e
l
f
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
a
r
e
s
 
&
&
 
!
s
e
l
f
.
p
a
r
a
l
l
e
l
_
a
i
_
q
u
e
u
e
s
.
a
l
l
o
w
s
_
p
a
r
a
l
l
e
l
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
A
 
s
u
p
e
r
w
e
a
p
o
n
 
t
y
p
e
'
s
 
`
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
C
l
a
s
s
`
 
a
r
r
a
y
 
i
n
d
e
x
 
(
i
t
s
 
 
 
 
/
/
/
 
`
[
S
u
p
e
r
W
e
a
p
o
n
T
y
p
e
s
]
`
 
p
o
s
i
t
i
o
n
,
 
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
)
,
 
t
h
e
 
v
a
l
u
e
 
 
 
 
/
/
/
 
`
S
u
p
e
r
W
e
a
p
o
n
=
`
 
s
t
o
r
e
s
 
(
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
 
`
+
0
x
1
6
F
0
`
)
.
 
 
 
 
p
u
b
 
f
n
 
s
u
p
e
r
_
w
e
a
p
o
n
_
i
n
d
e
x
(
&
s
e
l
f
,
 
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
u
s
i
z
e
>
 
{
 
 
 
 
 
 
 
 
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
n
a
t
i
v
e
_
p
r
o
c
e
s
s
i
n
g
:
:
s
u
p
e
r
_
w
e
a
p
o
n
_
i
n
d
e
x
_
o
f
_
n
a
m
e
(
 
 
 
 
 
 
 
 
 
 
 
 
i
d
,
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
s
u
p
e
r
_
w
e
a
p
o
n
_
o
r
d
e
r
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
S
t
r
i
n
g
:
:
a
s
_
s
t
r
)
,
 
 
 
 
 
 
 
 
)
 
 
 
 
}
 
 
 
 
/
/
/
 
L
o
o
k
 
u
p
 
a
 
p
a
r
t
i
c
l
e
 
t
y
p
e
 
b
y
 
I
D
.
 
P
a
n
i
c
s
 
i
f
 
`
i
d
`
 
i
s
 
o
u
t
 
o
f
 
r
a
n
g
e
.
 
 
 
 
p
u
b
 
f
n
 
p
a
r
t
i
c
l
e
_
t
y
p
e
(
&
s
e
l
f
,
 
i
d
:
 
P
a
r
t
i
c
l
e
T
y
p
e
I
d
)
 
-
>
 
&
P
a
r
t
i
c
l
e
T
y
p
e
 
{
 
 
 
 
 
 
 
 
&
s
e
l
f
.
p
a
r
t
i
c
l
e
_
t
y
p
e
s
[
i
d
.
0
 
a
s
 
u
s
i
z
e
]
 
 
 
 
}
 
 
 
 
/
/
/
 
I
t
e
r
a
t
e
 
e
v
e
r
y
 
p
a
r
s
e
d
 
`
[
P
a
r
t
i
c
l
e
s
]
`
 
d
e
f
i
n
i
t
i
o
n
.
 
 
 
 
p
u
b
 
f
n
 
p
a
r
t
i
c
l
e
_
t
y
p
e
s
_
i
t
e
r
(
&
s
e
l
f
)
 
-
>
 
i
m
p
l
 
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
&
P
a
r
t
i
c
l
e
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
a
r
t
i
c
l
e
_
t
y
p
e
s
.
i
t
e
r
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
L
o
o
k
 
u
p
 
a
 
p
a
r
t
i
c
l
e
 
s
y
s
t
e
m
 
t
y
p
e
 
b
y
 
I
D
.
 
P
a
n
i
c
s
 
i
f
 
`
i
d
`
 
i
s
 
o
u
t
 
o
f
 
r
a
n
g
e
.
 
 
 
 
p
u
b
 
f
n
 
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
(
&
s
e
l
f
,
 
i
d
:
 
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
d
)
 
-
>
 
&
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
 
{
 
 
 
 
 
 
 
 
&
s
e
l
f
.
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
[
i
d
.
0
 
a
s
 
u
s
i
z
e
]
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
a
n
 
o
r
d
i
n
a
l
 
i
n
 
t
h
e
 
n
a
t
i
v
e
 
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
 
r
e
g
i
s
t
r
y
 
A
8
3
D
6
C
.
 
 
 
 
p
u
b
 
f
n
 
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
_
i
d
_
b
y
_
i
n
d
e
x
(
&
s
e
l
f
,
 
i
n
d
e
x
:
 
i
3
2
)
 
-
>
 
O
p
t
i
o
n
<
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
d
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
i
n
d
e
x
 
=
 
u
s
i
z
e
:
:
t
r
y
_
f
r
o
m
(
i
n
d
e
x
)
.
o
k
(
)
?
;
 
 
 
 
 
 
 
 
s
e
l
f
.
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
i
n
d
e
x
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
_
|
 
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
d
(
i
n
d
e
x
 
a
s
 
u
3
2
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
a
 
p
a
r
t
i
c
l
e
 
t
y
p
e
 
n
a
m
e
 
t
o
 
i
t
s
 
I
D
 
(
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
)
.
 
 
 
 
p
u
b
 
f
n
 
p
_
t
y
p
e
_
i
d
_
b
y
_
n
a
m
e
(
&
s
e
l
f
,
 
n
a
m
e
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
P
a
r
t
i
c
l
e
T
y
p
e
I
d
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
a
r
t
i
c
l
e
_
t
y
p
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
i
t
e
r
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
p
o
s
i
t
i
o
n
(
|
p
a
r
t
i
c
l
e
|
 
p
a
r
t
i
c
l
e
.
n
a
m
e
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
n
a
m
e
)
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
i
n
d
e
x
|
 
P
a
r
t
i
c
l
e
T
y
p
e
I
d
(
i
n
d
e
x
 
a
s
 
u
3
2
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
a
 
p
a
r
t
i
c
l
e
 
s
y
s
t
e
m
 
t
y
p
e
 
n
a
m
e
 
t
o
 
i
t
s
 
I
D
 
(
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
)
.
 
 
 
 
p
u
b
 
f
n
 
p
s
_
t
y
p
e
_
i
d
_
b
y
_
n
a
m
e
(
&
s
e
l
f
,
 
n
a
m
e
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
P
a
r
t
i
c
l
e
S
y
s
t
e
m
T
y
p
e
I
d
>
 
{
 
 
 
 
 
 
 
 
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
n
a
t
i
v
e
_
s
t
r
i
n
g
:
:
w
i
t
h
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
n
a
m
e
,
 
|
k
e
y
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
_
b
y
_
n
a
m
e
.
g
e
t
(
k
e
y
)
.
c
o
p
i
e
d
(
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
 
 
 
/
/
/
 
P
a
r
s
e
d
 
V
o
x
e
l
A
n
i
m
 
T
y
p
e
s
 
i
n
 
t
h
e
i
r
 
r
e
t
a
i
n
e
d
 
r
e
g
i
s
t
r
y
 
o
r
d
e
r
.
 
 
 
 
p
u
b
 
f
n
 
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
_
i
t
e
r
(
&
s
e
l
f
)
 
-
>
 
i
m
p
l
 
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
&
V
o
x
e
l
A
n
i
m
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
.
i
t
e
r
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
L
o
o
k
 
u
p
 
a
 
`
[
V
o
x
e
l
A
n
i
m
s
]
`
 
t
y
p
e
 
b
y
 
I
D
.
 
P
a
n
i
c
s
 
i
f
 
`
i
d
`
 
i
s
 
o
u
t
 
o
f
 
r
a
n
g
e
.
 
 
 
 
p
u
b
 
f
n
 
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
(
&
s
e
l
f
,
 
i
d
:
 
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
)
 
-
>
 
&
V
o
x
e
l
A
n
i
m
T
y
p
e
 
{
 
 
 
 
 
 
 
 
&
s
e
l
f
.
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
[
i
d
.
0
 
a
s
 
u
s
i
z
e
]
 
 
 
 
}
 
 
 
 
/
/
/
 
[
`
S
e
l
f
:
:
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
`
]
,
 
o
r
 
`
N
o
n
e
`
 
f
o
r
 
a
n
 
i
d
 
t
h
e
s
e
 
r
u
l
e
s
 
d
o
 
n
o
t
 
h
o
l
d
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
f
i
n
d
_
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
(
&
s
e
l
f
,
 
i
d
:
 
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
)
 
-
>
 
O
p
t
i
o
n
<
&
V
o
x
e
l
A
n
i
m
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
.
g
e
t
(
i
d
.
0
 
a
s
 
u
s
i
z
e
)
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
a
 
`
[
V
o
x
e
l
A
n
i
m
s
]
`
 
t
y
p
e
 
n
a
m
e
 
t
o
 
i
t
s
 
I
D
 
(
c
a
s
e
-
i
n
s
e
n
s
i
t
i
v
e
)
.
 
 
 
 
p
u
b
 
f
n
 
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
_
i
d
_
b
y
_
n
a
m
e
(
&
s
e
l
f
,
 
n
a
m
e
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
V
o
x
e
l
A
n
i
m
T
y
p
e
I
d
>
 
{
 
 
 
 
 
 
 
 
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
n
a
t
i
v
e
_
s
t
r
i
n
g
:
:
w
i
t
h
_
a
s
c
i
i
_
u
p
p
e
r
c
a
s
e
(
n
a
m
e
,
 
|
k
e
y
|
 
{
 
 
 
 
 
 
 
 
 
 
 
 
s
e
l
f
.
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
_
b
y
_
n
a
m
e
.
g
e
t
(
k
e
y
)
.
c
o
p
i
e
d
(
)
 
 
 
 
 
 
 
 
}
)
 
 
 
 
}
 
 
 
 
/
/
/
 
N
u
m
b
e
r
 
o
f
 
`
[
V
o
x
e
l
A
n
i
m
s
]
`
 
t
y
p
e
s
 
l
o
a
d
e
d
,
 
a
l
s
o
 
u
s
e
d
 
t
o
 
v
a
l
i
d
a
t
e
 
s
a
v
e
d
 
I
D
s
.
 
 
 
 
p
u
b
 
f
n
 
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
_
c
o
u
n
t
(
&
s
e
l
f
)
 
-
>
 
u
s
i
z
e
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
.
l
e
n
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
N
u
m
b
e
r
 
o
f
 
p
a
r
t
i
c
l
e
 
t
y
p
e
s
 
l
o
a
d
e
d
 
f
r
o
m
 
`
[
P
a
r
t
i
c
l
e
s
]
`
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
p
a
r
t
i
c
l
e
_
t
y
p
e
_
c
o
u
n
t
(
&
s
e
l
f
)
 
-
>
 
u
s
i
z
e
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
a
r
t
i
c
l
e
_
t
y
p
e
s
.
l
e
n
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
N
u
m
b
e
r
 
o
f
 
p
a
r
t
i
c
l
e
 
s
y
s
t
e
m
 
t
y
p
e
s
 
l
o
a
d
e
d
 
f
r
o
m
 
`
[
P
a
r
t
i
c
l
e
S
y
s
t
e
m
s
]
`
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
_
c
o
u
n
t
(
&
s
e
l
f
)
 
-
>
 
u
s
i
z
e
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
.
l
e
n
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
`
g
r
o
u
p
`
'
s
 
`
[
G
e
n
e
r
a
l
]
 
P
r
e
r
e
q
u
i
s
i
t
e
*
`
 
l
i
s
t
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
p
r
e
r
e
q
u
i
s
i
t
e
_
l
i
s
t
(
&
s
e
l
f
,
 
g
r
o
u
p
:
 
P
r
e
r
e
q
u
i
s
i
t
e
G
r
o
u
p
)
 
-
>
 
&
[
P
r
e
r
e
q
u
i
s
i
t
e
]
 
{
 
 
 
 
 
 
 
 
&
s
e
l
f
.
p
r
e
r
e
q
u
i
s
i
t
e
_
l
i
s
t
s
[
g
r
o
u
p
.
i
n
d
e
x
(
)
]
 
 
 
 
}
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
_
g
r
o
u
p
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
e
n
t
r
y
:
 
P
r
e
r
e
q
u
i
s
i
t
e
,
 
 
 
 
)
 
-
>
 
O
p
t
i
o
n
<
&
G
e
n
e
r
i
c
P
r
e
r
e
q
u
i
s
i
t
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
s
 
 
 
 
 
 
 
 
 
 
 
 
.
a
s
_
r
e
f
(
)
?
 
 
 
 
 
 
 
 
 
 
 
 
.
g
r
o
u
p
(
e
n
t
r
y
.
g
r
o
u
p
_
i
n
d
e
x
(
)
?
)
 
 
 
 
}
 
 
 
 
/
/
/
 
A
r
e
s
 
T
e
c
h
n
o
T
y
p
e
E
x
t
:
:
I
s
G
e
n
e
r
i
c
P
r
e
r
e
q
u
i
s
i
t
e
1
0
0
3
D
D
0
0
 
a
n
d
 
i
t
s
 
s
i
x
 
F
o
o
t
 
 
 
 
/
/
/
 
l
i
f
e
c
y
c
l
e
 
c
a
l
l
e
r
s
1
0
0
4
E
7
5
0
.
.
1
0
0
4
E
8
B
9
.
 
F
o
r
 
a
 
n
o
r
m
a
l
 
f
r
e
s
h
 
m
a
t
c
h
 
T
y
p
e
s
 
 
 
 
/
/
/
 
f
i
n
i
s
h
 
l
o
a
d
i
n
g
 
b
e
f
o
r
e
 
t
h
e
s
e
 
c
h
e
c
k
s
.
 
R
e
t
a
i
n
 
a
n
 
i
m
m
u
t
a
b
l
e
 
O
(
1
)
 
m
e
m
b
e
r
s
h
i
p
 
 
 
 
/
/
/
 
p
r
o
j
e
c
t
i
o
n
,
 
r
a
t
h
e
r
 
t
h
a
n
 
s
c
a
n
n
i
n
g
 
e
v
e
r
y
 
g
r
o
u
p
 
f
o
r
 
e
a
c
h
 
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
.
 
 
 
 
/
/
/
 
O
r
i
g
i
n
a
l
 
c
a
c
h
e
/
l
i
v
e
-
r
e
r
e
a
d
 
l
i
m
i
t
s
:
 
r
u
l
e
s
_
o
r
a
c
l
e
/
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
s
.
m
d
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
i
s
_
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
_
a
l
t
e
r
n
a
t
e
(
 
 
 
 
 
 
 
 
&
s
e
l
f
,
 
 
 
 
 
 
 
 
c
a
t
e
g
o
r
y
:
 
O
b
j
e
c
t
C
a
t
e
g
o
r
y
,
 
 
 
 
 
 
 
 
i
d
:
 
&
s
t
r
,
 
 
 
 
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
o
b
j
e
c
t
_
c
a
t
e
g
o
r
y
_
i
n
d
e
x
 
 
 
 
 
 
 
 
 
 
 
 
.
g
e
t
(
c
a
t
e
g
o
r
y
,
 
i
d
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
h
a
n
d
l
e
|
 
s
e
l
f
.
a
r
e
s
_
p
r
e
r
e
q
u
i
s
i
t
e
_
a
l
t
e
r
n
a
t
e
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
h
a
n
d
l
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
R
e
s
o
l
v
e
 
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
 
F
r
e
e
U
n
i
t
,
 
r
e
a
d
 
b
y
 
G
r
a
n
d
_
O
p
e
n
i
n
g
4
4
6
A
A
9
.
 
T
h
e
 
n
a
t
i
v
e
 
 
 
 
/
/
/
 
t
a
i
l
 
d
o
e
s
 
n
o
t
 
r
e
q
u
i
r
e
 
R
e
f
i
n
e
r
y
;
 
t
h
e
 
t
y
p
e
 
r
e
a
d
e
r
 
h
a
s
 
a
l
r
e
a
d
y
 
a
l
l
o
c
a
t
e
d
 
 
 
 
/
/
/
 
a
 
r
e
f
e
r
e
n
c
e
d
 
U
n
i
t
T
y
p
e
,
 
i
n
c
l
u
d
i
n
g
 
n
a
m
e
s
 
a
b
s
e
n
t
 
f
r
o
m
 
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
.
 
 
 
 
p
u
b
 
f
n
 
b
u
i
l
d
i
n
g
_
f
r
e
e
_
u
n
i
t
(
&
s
e
l
f
,
 
s
t
r
u
c
t
u
r
e
_
i
d
:
 
&
s
t
r
)
 
-
>
 
O
p
t
i
o
n
<
&
s
t
r
>
 
{
 
 
 
 
 
 
 
 
l
e
t
 
o
b
j
 
=
 
s
e
l
f
.
o
b
j
e
c
t
(
s
t
r
u
c
t
u
r
e
_
i
d
)
?
;
 
 
 
 
 
 
 
 
l
e
t
 
f
r
e
e
_
u
n
i
t
 
=
 
o
b
j
.
f
r
e
e
_
u
n
i
t
.
a
s
_
d
e
r
e
f
(
)
?
;
 
 
 
 
 
 
 
 
l
e
t
 
r
e
s
o
l
v
e
d
 
=
 
s
e
l
f
.
o
b
j
e
c
t
(
f
r
e
e
_
u
n
i
t
)
?
;
 
 
 
 
 
 
 
 
S
o
m
e
(
r
e
s
o
l
v
e
d
.
i
d
.
a
s
_
s
t
r
(
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
W
h
e
t
h
e
r
 
a
 
h
a
r
v
e
s
t
e
r
 
t
y
p
e
 
m
a
y
 
d
o
c
k
 
a
t
 
a
 
s
p
e
c
i
f
i
c
 
s
t
r
u
c
t
u
r
e
 
a
c
c
o
r
d
i
n
g
 
t
o
 
D
o
c
k
=
.
 
 
 
 
p
u
b
 
f
n
 
h
a
r
v
e
s
t
e
r
_
c
a
n
_
d
o
c
k
_
a
t
(
&
s
e
l
f
,
 
h
a
r
v
e
s
t
e
r
_
i
d
:
 
&
s
t
r
,
 
s
t
r
u
c
t
u
r
e
_
i
d
:
 
&
s
t
r
)
 
-
>
 
b
o
o
l
 
{
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
h
a
r
v
e
s
t
e
r
)
 
=
 
s
e
l
f
.
o
b
j
e
c
t
(
h
a
r
v
e
s
t
e
r
_
i
d
)
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
l
e
t
 
S
o
m
e
(
_
s
t
r
u
c
t
u
r
e
)
 
=
 
s
e
l
f
.
o
b
j
e
c
t
(
s
t
r
u
c
t
u
r
e
_
i
d
)
 
e
l
s
e
 
{
 
 
 
 
 
 
 
 
 
 
 
 
r
e
t
u
r
n
 
f
a
l
s
e
;
 
 
 
 
 
 
 
 
}
;
 
 
 
 
 
 
 
 
h
a
r
v
e
s
t
e
r
 
 
 
 
 
 
 
 
 
 
 
 
.
d
o
c
k
 
 
 
 
 
 
 
 
 
 
 
 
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
d
o
c
k
|
 
d
o
c
k
.
e
q
_
i
g
n
o
r
e
_
a
s
c
i
i
_
c
a
s
e
(
s
t
r
u
c
t
u
r
e
_
i
d
)
)
 
 
 
 
}
}
i
m
p
l
 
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
/
 
T
o
t
a
l
 
n
u
m
b
e
r
 
o
f
 
g
a
m
e
 
o
b
j
e
c
t
s
 
a
c
r
o
s
s
 
a
l
l
 
c
a
t
e
g
o
r
i
e
s
.
 
 
 
 
#
[
c
f
g
(
t
e
s
t
)
]
 
 
 
 
p
u
b
 
f
n
 
o
b
j
e
c
t
_
c
o
u
n
t
(
&
s
e
l
f
)
 
-
>
 
u
s
i
z
e
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
.
l
e
n
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
o
t
a
l
 
n
u
m
b
e
r
 
o
f
 
w
e
a
p
o
n
s
.
 
 
 
 
#
[
c
f
g
(
t
e
s
t
)
]
 
 
 
 
p
u
b
 
f
n
 
w
e
a
p
o
n
_
c
o
u
n
t
(
&
s
e
l
f
)
 
-
>
 
u
s
i
z
e
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
w
e
a
p
o
n
s
.
l
e
n
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
o
t
a
l
 
n
u
m
b
e
r
 
o
f
 
w
a
r
h
e
a
d
s
.
 
 
 
 
#
[
c
f
g
(
t
e
s
t
)
]
 
 
 
 
p
u
b
 
f
n
 
w
a
r
h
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
&
s
e
l
f
)
 
-
>
 
u
s
i
z
e
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
w
a
r
h
e
a
d
s
.
l
e
n
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
I
t
e
r
a
t
e
 
a
l
l
 
p
a
r
s
e
d
 
w
a
r
h
e
a
d
 
t
y
p
e
s
.
 
 
 
 
p
u
b
 
f
n
 
w
a
r
h
e
a
d
s
_
i
t
e
r
(
&
s
e
l
f
)
 
-
>
 
i
m
p
l
 
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
&
W
a
r
h
e
a
d
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
w
a
r
h
e
a
d
s
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
u
e
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
h
a
n
d
l
e
|
 
&
s
e
l
f
.
w
a
r
h
e
a
d
_
t
y
p
e
s
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
)
 
 
 
 
}
 
 
 
 
/
/
/
 
E
v
e
r
y
 
w
a
r
h
e
a
d
 
w
i
t
h
 
i
t
s
 
I
D
,
 
i
n
 
t
h
e
 
I
D
 
m
a
p
'
s
 
o
r
d
e
r
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
w
a
r
h
e
a
d
_
e
n
t
r
i
e
s
(
&
s
e
l
f
)
 
-
>
 
i
m
p
l
 
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
(
&
S
t
r
i
n
g
,
 
&
W
a
r
h
e
a
d
T
y
p
e
)
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
w
a
r
h
e
a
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
(
i
d
,
 
h
a
n
d
l
e
)
|
 
(
i
d
,
 
&
s
e
l
f
.
w
a
r
h
e
a
d
_
t
y
p
e
s
[
h
a
n
d
l
e
.
0
 
a
s
 
u
s
i
z
e
]
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
I
t
e
r
a
t
e
 
a
l
l
 
p
a
r
s
e
d
 
w
e
a
p
o
n
 
t
y
p
e
s
.
 
 
 
 
p
u
b
 
f
n
 
w
e
a
p
o
n
s
_
i
t
e
r
(
&
s
e
l
f
)
 
-
>
 
i
m
p
l
 
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
&
W
e
a
p
o
n
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
w
e
a
p
o
n
s
 
 
 
 
 
 
 
 
 
 
 
 
.
v
a
l
u
e
s
(
)
 
 
 
 
 
 
 
 
 
 
 
 
.
m
a
p
(
|
&
h
a
n
d
l
e
|
 
s
e
l
f
.
w
e
a
p
o
n
_
b
y
_
h
a
n
d
l
e
(
h
a
n
d
l
e
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
E
v
e
r
y
 
w
e
a
p
o
n
 
w
i
t
h
 
i
t
s
 
I
D
,
 
i
n
 
t
h
e
 
I
D
 
m
a
p
'
s
 
o
r
d
e
r
.
 
 
 
 
p
u
b
(
s
u
p
e
r
)
 
f
n
 
w
e
a
p
o
n
_
e
n
t
r
i
e
s
(
&
s
e
l
f
)
 
-
>
 
i
m
p
l
 
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
(
&
S
t
r
i
n
g
,
 
&
W
e
a
p
o
n
T
y
p
e
)
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
w
e
a
p
o
n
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
(
i
d
,
 
&
h
a
n
d
l
e
)
|
 
(
i
d
,
 
s
e
l
f
.
w
e
a
p
o
n
_
b
y
_
h
a
n
d
l
e
(
h
a
n
d
l
e
)
)
)
 
 
 
 
}
 
 
 
 
/
/
/
 
T
o
t
a
l
 
n
u
m
b
e
r
 
o
f
 
p
r
o
j
e
c
t
i
l
e
s
.
 
 
 
 
#
[
c
f
g
(
a
n
y
(
t
e
s
t
,
 
f
e
a
t
u
r
e
 
=
 
"
t
e
s
t
-
s
u
p
p
o
r
t
"
)
)
]
 
 
 
 
p
u
b
 
f
n
 
p
r
o
j
e
c
t
i
l
e
_
c
o
u
n
t
(
&
s
e
l
f
)
 
-
>
 
u
s
i
z
e
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
s
.
l
e
n
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
I
t
e
r
a
t
e
 
o
v
e
r
 
a
l
l
 
g
a
m
e
 
o
b
j
e
c
t
s
 
i
n
 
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
y
.
 
 
 
 
p
u
b
 
f
n
 
a
l
l
_
o
b
j
e
c
t
s
(
&
s
e
l
f
)
 
-
>
 
i
m
p
l
 
I
t
e
r
a
t
o
r
<
I
t
e
m
 
=
 
&
O
b
j
e
c
t
T
y
p
e
>
 
{
 
 
 
 
 
 
 
 
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
.
i
t
e
r
(
)
 
 
 
 
}
 
 
 
 
/
/
/
 
V
i
s
i
t
 
A
l
p
h
a
I
m
a
g
e
 
n
a
m
e
s
 
o
n
l
y
 
f
o
r
 
t
y
p
e
d
 
f
a
m
i
l
i
e
s
 
w
h
o
s
e
 
n
a
t
i
v
e
 
 
 
 
/
/
/
 
O
b
j
e
c
t
T
y
p
e
C
l
a
s
s
 
r
e
a
d
e
r
 
h
a
s
 
a
n
 
a
l
l
o
c
a
t
e
d
 
R
u
s
t
 
o
w
n
e
r
.
 
A
n
i
m
T
y
p
e
 
n
a
m
e
s
 
a
r
e
 
 
 
 
/
/
/
 
r
e
s
t
r
i
c
t
e
d
 
t
o
 
A
R
T
 
b
o
d
i
e
s
 
a
d
m
i
t
t
e
d
 
b
y
 
t
h
e
 
R
u
l
e
s
 
p
r
o
c
e
s
s
o
r
.
 
 
 
 
p
u
b
(
c
r
a
t
e
)
 
f
n
 
v
i
s
i
t
_
a
l
p
h
a
_
i
m
a
g
e
_
n
a
m
e
s
(
&
s
e
l
f
,
 
m
u
t
 
v
i
s
i
t
:
 
i
m
p
l
 
F
n
M
u
t
(
&
s
t
r
)
)
 
{
 
 
 
 
 
 
 
 
f
o
r
 
o
b
j
e
c
t
 
i
n
 
&
s
e
l
f
.
o
b
j
e
c
t
_
l
i
s
t
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
t
(
&
o
b
j
e
c
t
.
a
l
p
h
a
_
i
m
a
g
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
p
r
o
j
e
c
t
i
l
e
 
i
n
 
s
e
l
f
.
p
r
o
j
e
c
t
i
l
e
s
_
i
t
e
r
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
t
(
&
p
r
o
j
e
c
t
i
l
e
.
a
l
p
h
a
_
i
m
a
g
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
p
a
r
t
i
c
l
e
 
i
n
 
&
s
e
l
f
.
p
a
r
t
i
c
l
e
_
t
y
p
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
t
(
&
p
a
r
t
i
c
l
e
.
a
l
p
h
a
_
i
m
a
g
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
s
y
s
t
e
m
 
i
n
 
&
s
e
l
f
.
p
a
r
t
i
c
l
e
_
s
y
s
t
e
m
_
t
y
p
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
t
(
&
s
y
s
t
e
m
.
a
l
p
h
a
_
i
m
a
g
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
_
,
 
s
m
u
d
g
e
)
 
i
n
 
s
e
l
f
.
s
m
u
d
g
e
_
t
y
p
e
s
.
i
t
e
r
_
w
i
t
h
_
i
d
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
t
(
&
s
m
u
d
g
e
.
a
l
p
h
a
_
i
m
a
g
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
t
e
r
r
a
i
n
 
i
n
 
s
e
l
f
.
t
e
r
r
a
i
n
_
o
b
j
e
c
t
_
t
y
p
e
s
.
v
a
l
u
e
s
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
t
(
&
t
e
r
r
a
i
n
.
a
l
p
h
a
_
i
m
a
g
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
v
o
x
e
l
_
a
n
i
m
 
i
n
 
&
s
e
l
f
.
v
o
x
e
l
_
a
n
i
m
_
t
y
p
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
t
(
&
v
o
x
e
l
_
a
n
i
m
.
a
l
p
h
a
_
i
m
a
g
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
i
m
a
g
e
_
n
a
m
e
 
i
n
 
s
e
l
f
.
o
v
e
r
l
a
y
_
r
e
g
i
s
t
r
y
(
)
.
a
l
p
h
a
_
i
m
a
g
e
s
(
)
 
{
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
t
(
i
m
a
g
e
_
n
a
m
e
)
;
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
f
o
r
 
(
n
a
m
e
,
 
a
d
m
i
t
t
e
d
)
 
i
n
 
&
s
e
l
f
.
a
n
i
m
_
t
y
p
e
_
a
r
t
_
r
e
a
d
_
s
t
a
t
e
s
 
{
 
 
 
 
 
 
 
 
 
 
 
 
i
f
 
*
a
d
m
i
t
t
e
d
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
l
e
t
 
S
o
m
e
(
c
o
n
f
i
g
)
 
=
 
s
e
l
f
.
a
r
t
_
r
e
g
i
s
t
r
y
.
a
n
i
m
_
r
u
n
t
i
m
e
_
c
o
n
f
i
g
(
n
a
m
e
)
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
&
&
 
c
o
n
f
i
g
.
a
r
t
_
b
o
d
y
_
r
e
a
d
 
 
 
 
 
 
 
 
 
 
 
 
{
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
v
i
s
i
t
(
&
c
o
n
f
i
g
.
a
l
p
h
a
_
i
m
a
g
e
)
;
 
 
 
 
 
 
 
 
 
 
 
 
}
 
 
 
 
 
 
 
 
}
 
 
 
 
}
}