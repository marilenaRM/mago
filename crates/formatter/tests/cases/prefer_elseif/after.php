<?php

if ($a) {
    a();
} elseif ($b) {
    b();
} elseif ($c) {
    c();
} elseif ($d) {
    d();
} else {
    e();
}

if ($a) {
    a();
} else /* keep */ if ($b) {
    b();
}

if ($a) {
    a();
} else if ($b):
    b();
endif;

if ($a)
    a();
elseif ($b)
    b();
else
    c();

if ($a)
    a();
elseif ($b) // Comment
    b();
else
    c();
