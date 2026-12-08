# Past-intake spot check

20 cells per past intake, drawn with a fixed seed from the courses UniPath LK shows, each read back
from the official UGC PDF by position: the row of the district label, and the column whose header
names the course and university. Where headers are abbreviated or repeat (several ENGINEERING
columns), the column is found by its position among the values in that row instead ("column order").
This does not use the dataset's extractor. Script: `scripts/history_spot_check.py`. PDFs: the
`source_url` of each intake in `data/sources.json`, SHA-256 verified before reading.
This checks a sample; it is not a cell-by-cell check of every intake.

Result: 180 of 180 cells match.

## 2024/25: G.C.E. (A/L) Examination 2024 (after re-scrutiny)

PDF: https://www.ugc.ac.lk/downloads/admissions/cutoff_2025/COP_2024_2025-ENGLISH_Final.pdf (SHA-256 `eee1dabff31ea41e…`)

| Course | University | District | Dataset | PDF | Page | Column found by | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| BIOSYSTEMS TECHNOLOGY (BST) | Sabaragamuwa University of Sri Lanka | Kalutara | 1.1353 | 1.1353 | 9 | header | match |
| MANAGEMENT AND INFORMATION TECHNOLOGY (SEUSL) | South Eastern University of Sri Lanka | Kurunegala | 1.3647 | 1.3647 | 8 | column order | match |
| SOFTWARE ENGINEERING | University of Sri Jayewardenepura | Trincomalee | NQC | NQC | 6 | header | match |
| COMPUTER SCIENCE | University of Colombo School of Computing | Monaragala | NQC | NQC | 2 | header | match |
| MEDICINE | Eastern University, Sri Lanka | Hambantota | NQC | NQC | 1 | header | match |
| MEDICINE | University of Moratuwa | Monaragala | 1.9518 | 1.9518 | 1 | header | match |
| LAW | University of Jaffna | Nuwara Eliya | 1.7558 | 1.7558 | 4 | header | match |
| AQUATIC BIORESOURCES | University of Sri Jayewardenepura | Nuwara Eliya | 0.9319 | 0.9319 | 4 | header | match |
| STATISTICS & OPERATIONS RESEARCH | University of Peradeniya | Monaragala | 1.2152 | 1.2152 | 6 | header | match |
| PHYSICAL SCIENCE | University of Colombo | Jaffna | 1.4109 | 1.4109 | 2 | header | match |
| BIOLOGICAL SCIENCE | University of Kelaniya | Vavuniya | NQC | NQC | 2 | header | match |
| ENGINEERING TECHNOLOGY (ET) | Rajarata University of Sri Lanka | Polonnaruwa | 1.1587 | 1.1587 | 9 | header | match |
| COMMERCE | South Eastern University of Sri Lanka | Gampaha | 1.2415 | 1.2415 | 4 | header | match |
| FINANCIAL ENGINEERING | University of Kelaniya | Colombo | 1.6718 | 1.6718 | 4 | header | match |
| ENVIRONMENTAL CONSERVATION & MANAGEMENT | University of Kelaniya | Anuradhapura | 1.0202 | 1.0202 | 7 | column order | match |
| ENGINEERING TECHNOLOGY (ET) | University of Kelaniya | Batticaloa | 1.8268 | 1.8268 | 9 | header | match |
| AYURVEDA MEDICINE & SURGERY | University of Colombo | Mannar | NQC | NQC | 6 | header | match |
| INFORMATION AND COMMUNICATION TECHNOLOGY (ICT) | Rajarata University of Sri Lanka | Kurunegala | 1.2958 | 1.2958 | 6 | column order | match |
| PHYSICAL SCIENCE | University of Sri Jayewardenepura | Mullaitivu | NQC | NQC | 3 | header | match |
| ENGINEERING TECHNOLOGY (ET) | University of Ruhuna | Kilinochchi | NQC | NQC | 9 | header | match |

## 2023/24: G.C.E. (A/L) Examination 2023 (after re-scrutiny)

PDF: https://www.ugc.ac.lk/downloads/admissions/cutoff_2024/COP_2023_2024-ENGLISH_AR_A4.pdf (SHA-256 `7d03c7e3e46e48fa…`)

| Course | University | District | Dataset | PDF | Page | Column found by | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| FASHION DESIGN & PRODUCT DEVELOPMENT | University of Moratuwa | Jaffna | NQC | NQC | 7 | header | match |
| UNANI MEDICINE & SURGERY | University of Colombo | Ratnapura | 0.7410 | 0.7410 | 8 | header | match |
| MEDICAL LABORATORY SCIENCES | University of Peradeniya | Anuradhapura | NQC | NQC | 9 | header | match |
| DENTAL SURGERY | University of Peradeniya | Kandy | 1.7681 | 1.7681 | 3 | header | match |
| ENGINEERING TECHNOLOGY (ET) | Wayamba University of Sri Lanka | Kurunegala | 1.2683 | 1.2683 | 11 | header | match |
| ARTS | University of Kelaniya | Kurunegala | 1.4179 | 1.4179 | 6 | header | match |
| URBAN BIORESOURCES | University of Sri Jayewardenepura | Kandy | 0.8637 | 0.8637 | 6 | header | match |
| ARTS (SP) / MASS MEDIA | University of Colombo - Sri Palee Campus | Badulla | 1.1093 | 1.1093 | 6 | header | match |
| BIOSYSTEMS TECHNOLOGY (BST) | Eastern University, Sri Lanka | Nuwara Eliya | 1.1036 | 1.1036 | 11 | header | match |
| MEDICAL LABORATORY SCIENCES | University of Jaffna | Badulla | 1.4093 | 1.4093 | 9 | header | match |
| ARTS-INFORMATION TECHNOLOGY | University of Sri Jayewardenepura | Ampara | 1.7807 | 1.7807 | 6 | header | match |
| SOCIAL WORK | University of Peradeniya | Badulla | 1.7406 | 1.7406 | 6 | header | match |
| ARTS | University of Ruhuna | Colombo | 1.3336 | 1.3336 | 6 | header | match |
| ENVIRONMENTAL CONSERVATION & MANAGEMENT | University of Kelaniya | Colombo | 0.9778 | 0.9778 | 9 | header | match |
| AGRI BUSINESS MANAGEMENT | University of Ruhuna | Vavuniya | 0.4383 | 0.4383 | 10 | header | match |
| APPLIED SCIENCES (PHY.SC) | Rajarata University of Sri Lanka | Badulla | 0.8887 | 0.8887 | 5 | header | match |
| INFORMATION COMMUNICATION TECHNOLOGY | South Eastern University of Sri Lanka | Colombo | 1.0226 | 1.0226 | 11 | header | match |
| ARCHITECTURE | University of Moratuwa | Polonnaruwa | 0.9660 | 0.9660 | 7 | column order | match |
| ANIMAL SCIENCE & FISHERIES | University of Peradeniya | Kalutara | 1.0599 | 1.0599 | 9 | header | match |
| COMMUNICATION STUDIES | Trincomalee Campus, Eastern University, Sri Lanka | Kurunegala | 1.2513 | 1.2513 | 7 | header | match |

## 2022/23: G.C.E. (A/L) Examination 2022 (after re-scrutiny)

PDF: https://www.ugc.ac.lk/downloads/admissions/cutoff_2023/COP_2022_2023-ENGLISH_AR_A4.pdf (SHA-256 `0fc95619d1a08f47…`)

| Course | University | District | Dataset | PDF | Page | Column found by | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ENGLISH LANGUAGE & APPLIED LINGUISTICS | Uva Wellassa University of Sri Lanka | Ratnapura | 1.4209 | 1.4209 | 8 | header | match |
| MEDICINE | Rajarata University of Sri Lanka | Colombo | 1.8772 | 1.8772 | 1 | header | match |
| MEDICINE | Wayamba University of Sri Lanka | Colombo | 1.9152 | 1.9152 | 1 | header | match |
| BIOLOGICAL SCIENCE | University of Ruhuna | Nuwara Eliya | 1.0935 | 1.0935 | 2 | header | match |
| PHYSICAL SCIENCE | University of Peradeniya | Galle | 1.1534 | 1.1534 | 2 | header | match |
| APPLIED SCIENCES (PHY.SC) | Rajarata University of Sri Lanka | Ratnapura | 0.7793 | 0.7793 | 3 | header | match |
| APPLIED SCIENCES (BIO.SC) | University of Vavuniya, Sri Lanka | Mullaitivu | 0.6331 | 0.6331 | 2 | header | match |
| GEOGRAPHICAL INFORMATION SCIENCE | University of Peradeniya | Batticaloa | 1.9766 | 1.9766 | 6 | header | match |
| VETERINARY SCIENCE | University of Peradeniya | Kilinochchi | 1.6470 | 1.6470 | 1 | header | match |
| AGRICULTURAL TECHNOLOGY & MANAGEMENT | University of Peradeniya | Kalutara | 1.2884 | 1.2884 | 1 | header | match |
| BIOLOGICAL SCIENCE | South Eastern University of Sri Lanka | Hambantota | 0.7948 | 0.7948 | 2 | header | match |
| PLANTATION MANAGEMENT AND TECHNOLOGY | Uva Wellassa University of Sri Lanka | Mannar | 0.2077 | 0.2077 | 8 | header | match |
| BIOLOGICAL SCIENCE | University of Jaffna | Mullaitivu | 0.9179 | 0.9179 | 2 | header | match |
| INFORMATION COMMUNICATION TECHNOLOGY | University of Vavuniya, Sri Lanka | Polonnaruwa | 0.6690 | 0.6690 | 9 | header | match |
| URBAN BIORESOURCES | University of Sri Jayewardenepura | Hambantota | 0.8160 | 0.8160 | 4 | header | match |
| ENGINEERING | University of Peradeniya | Ampara | 1.9111 | 1.9111 | 2 | header | match |
| ACCOUNTING INFORMATION SYSTEMS | University of Kelaniya | Gampaha | 1.5243 | 1.5243 | 7 | header | match |
| AGRICULTURE | Eastern University, Sri Lanka | Monaragala | 0.4486 | 0.4486 | 1 | header | match |
| UNANI MEDICINE & SURGERY | University of Colombo | Galle | 0.9355 | 0.9355 | 6 | header | match |
| ENGINEERING TECHNOLOGY (ET) | Rajarata University of Sri Lanka | Mullaitivu | NQC | NQC | 9 | header | match |

## 2021/22: G.C.E. (A/L) Examination 2021 (before re-scrutiny)

PDF: https://www.ugc.ac.lk/downloads/admissions/cutoff_2022/COP_2021_2022-ENGLISH.pdf (SHA-256 `b5effd59cc98b28a…`)

| Course | University | District | Dataset | PDF | Page | Column found by | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| AGRICULTURE | Wayamba University of Sri Lanka | Badulla | 0.6920 | 0.6920 | 1 | header | match |
| APPLIED SCIENCES (PHY.SC) | Wayamba University of Sri Lanka | Ampara | 0.7672 | 0.7672 | 2 | header | match |
| HUMAN RESOURCE DEVELOPMENT | Uva Wellassa University of Sri Lanka | Kalutara | 1.4992 | 1.4992 | 4 | header | match |
| BIOSYSTEMS TECHNOLOGY (BST) | Wayamba University of Sri Lanka | Galle | 1.4533 | 1.4533 | 8 | header | match |
| DESIGN | University of Moratuwa | Mullaitivu | NQC | NQC | 4 | column order | match |
| SCIENCE AND TECHNOLOGY | Uva Wellassa University of Sri Lanka | Vavuniya | 0.8065 | 0.8065 | 7 | header | match |
| INFORMATION COMMUNICATION TECHNOLOGY | University of Sri Jayewardenepura | Kandy | 2.0142 | 2.0142 | 8 | header | match |
| MANAGEMENT | South Eastern University of Sri Lanka | Kandy | 1.3265 | 1.3265 | 3 | header | match |
| DRAMA & THEATRE | University of the Visual & Performing Arts | Batticaloa | NQC | NQC | 8 | header | match |
| MANAGEMENT | South Eastern University of Sri Lanka | Vavuniya | 0.7208 | 0.7208 | 3 | header | match |
| APPLIED SCIENCES (PHY.SC) | Trincomalee Campus, Eastern University, Sri Lanka | Hambantota | 0.7025 | 0.7025 | 3 | header | match |
| PHYSICAL SCIENCE -ICT | University of Sri Jayewardenepura | Galle | 0.9395 | 0.9395 | 8 | header | match |
| AGRICULTURE | Wayamba University of Sri Lanka | Ampara | 0.7005 | 0.7005 | 1 | header | match |
| MEDICINE | University of Jaffna | Polonnaruwa | 1.7790 | 1.7790 | 1 | header | match |
| AGRICULTURAL RESOURCE MANAGEMENT AND TECHNOLOGY | University of Ruhuna | Badulla | 0.7769 | 0.7769 | 7 | column order | match |
| STATISTICS & OPERATIONS RESEARCH | University of Peradeniya | Batticaloa | 1.2612 | 1.2612 | 5 | header | match |
| HOSPITALITY, TOURISM AND EVENTS MANAGEMENT | Uva Wellassa University of Sri Lanka | Gampaha | 1.1805 | 1.1805 | 7 | column order | match |
| NURSING | University of Sri Jayewardenepura | Nuwara Eliya | NQC | NQC | 5 | header | match |
| ENGINEERING | University of Moratuwa | Anuradhapura | 2.1239 | 2.1239 | 2 | column order | match |
| NURSING | University of Sri Jayewardenepura | Ratnapura | 1.1189 | 1.1189 | 5 | header | match |

## 2020/21 New: G.C.E. (A/L) Examination held in October, 2020 (after re-scrutiny) - New Syllabus

PDF: https://www.ugc.ac.lk/downloads/admissions/cutoff_2021/COP_2020_2021-ENGLISH_NEW_SYLLABUS.pdf (SHA-256 `a4bba62610ef823e…`)

| Course | University | District | Dataset | PDF | Page | Column found by | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ENGINEERING TECHNOLOGY (ET) | University of Jaffna | Monaragala | NQC | NQC | 9 | header | match |
| RADIOGRAPHY | University of Peradeniya | Colombo | 1.4798 | 1.4798 | 7 | header | match |
| ENGINEERING TECHNOLOGY (ET) | University of Colombo | Ampara | 1.9383 | 1.9383 | 9 | header | match |
| ARTS | Rajarata University of Sri Lanka | Kurunegala | 1.3865 | 1.3865 | 4 | header | match |
| MANAGEMENT | Eastern University, Sri Lanka | Kalutara | NQC | NQC | 3 | header | match |
| FILM & TELEVISION STUDIES | University of Kelaniya | Badulla | 1.0072 | 1.0072 | 10 | header | match |
| STATISTICS & OPERATIONS RESEARCH | University of Peradeniya | Kurunegala | 1.4344 | 1.4344 | 6 | header | match |
| ARTS | University of Jaffna | Mannar | 1.2607 | 1.2607 | 4 | header | match |
| DENTAL SURGERY | University of Peradeniya | Monaragala | 1.5696 | 1.5696 | 1 | header | match |
| INFORMATION COMMUNICATION TECHNOLOGY | University of Colombo | Ampara | 1.9270 | 1.9270 | 9 | column order | match |
| INFORMATION COMMUNICATION TECHNOLOGY | University of Ruhuna | Kegalle | 1.5992 | 1.5992 | 9 | column order | match |
| BIOSYSTEMS TECHNOLOGY (BST) | Rajarata University of Sri Lanka | Batticaloa | 1.2762 | 1.2762 | 9 | header | match |
| FOOD SCIENCE & TECHNOLOGY | Sabaragamuwa University of Sri Lanka | Trincomalee | 0.8712 | 0.8712 | 1 | header | match |
| ARCHITECTURE | University of Moratuwa | Gampaha | 0.8826 | 0.8826 | 5 | column order | match |
| ENGINEERING TECHNOLOGY (ET) | Uva Wellassa University of Sri Lanka | Kandy | 1.3000 | 1.3000 | 9 | header | match |
| ARCHITECTURE | University of Moratuwa | Ampara | -0.2810 | -0.2810 | 5 | column order | match |
| ENGINEERING | University of Sri Jayewardenepura | Kurunegala | 1.8031 | 1.8031 | 2 | header | match |
| APPLIED CHEMISTRY | University of Kelaniya | Trincomalee | 0.9547 | 0.9547 | 7 | header | match |
| BIOSYSTEMS TECHNOLOGY (BST) | Sabaragamuwa University of Sri Lanka | Anuradhapura | 1.3541 | 1.3541 | 9 | header | match |
| INFORMATION COMMUNICATION TECHNOLOGY | Rajarata University of Sri Lanka | Gampaha | 1.2627 | 1.2627 | 10 | column order | match |

## 2019/20 New: G.C.E. (A/L) Examination held in August, 2019 - New Syllabus

PDF: https://www.ugc.ac.lk/downloads/admissions/cutoff_2020/2019_2020-NEW_SYLLABUS_ENGLISH.pdf (SHA-256 `9c369838ca210bed…`)

| Course | University | District | Dataset | PDF | Page | Column found by | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| INFORMATION COMMUNICATION TECHNOLOGY | University of Kelaniya | Mullaitivu | NQC | NQC | 9 | column order | match |
| INDUSTRIAL STATISTICS & MATHEMATICAL FINANCE | University of Colombo | Kurunegala | 1.5600 | 1.5600 | 5 | column order | match |
| INFORMATION COMMUNICATION TECHNOLOGY | University of Colombo | Gampaha | 1.8117 | 1.8117 | 8 | column order | match |
| BIOLOGICAL SCIENCE | University of Sri Jayewardenepura | Nuwara Eliya | NQC | NQC | 2 | header | match |
| TRANSLATION STUDIES | Eastern University, Sri Lanka | Vavuniya | NQC | NQC | 9 | header | match |
| COMMERCE | University of Jaffna | Mannar | 1.2716 | 1.2716 | 4 | header | match |
| ARTS (SAB) - A [Arts Stream] | Sabaragamuwa University of Sri Lanka | Jaffna | 1.4614 | 1.4614 | 4 | header | match |
| MARINE AND FRESHWATER SCIENCES | University of Ruhuna | Trincomalee | 1.0695 | 1.0695 | 7 | header | match |
| AGRICULTURE | University of Jaffna | Kegalle | 1.1130 | 1.1130 | 1 | header | match |
| ARTS | Eastern University, Sri Lanka | Kandy | 1.1243 | 1.1243 | 4 | header | match |
| COMPUTER SCIENCE | University of Kelaniya | Matara | 1.7111 | 1.7111 | 2 | header | match |
| INFORMATION COMMUNICATION TECHNOLOGY | University of Kelaniya | Polonnaruwa | NQC | NQC | 9 | column order | match |
| MANAGEMENT STUDIES (TV) - A [Commerce Stream] | Trincomalee Campus, Eastern University, Sri Lanka | Kurunegala | 1.2742 | 1.2742 | 5 | column order | match |
| PHYSICAL EDUCATION | Sabaragamuwa University of Sri Lanka | Anuradhapura | -0.0182 | -0.0182 | 7 | header | match |
| INFORMATION COMMUNICATION TECHNOLOGY | University of Kelaniya | Kegalle | 1.5059 | 1.5059 | 9 | column order | match |
| MANAGEMENT | University of Peradeniya | Kurunegala | 1.6029 | 1.6029 | 3 | header | match |
| BIOLOGICAL SCIENCE | University of Sri Jayewardenepura | Kegalle | 1.5485 | 1.5485 | 2 | header | match |
| ENGINEERING TECHNOLOGY (ET) | Wayamba University of Sri Lanka | Trincomalee | NQC | NQC | 8 | header | match |
| INFORMATION COMMUNICATION TECHNOLOGY | University of Vavuniya, Sri Lanka | Vavuniya | -0.0093 | -0.0093 | 9 | column order | match |
| SIDDHA MEDICINE & SURGERY | Trincomalee Campus, Eastern University, Sri Lanka | Ratnapura | 0.9385 | 0.9385 | 6 | header | match |

## 2019/20 Old: G.C.E. (A/L) Examination held in August, 2019 - Old Syllabus

PDF: https://www.ugc.ac.lk/downloads/admissions/cutoff_2020/2019_2020-OLD_SYLLABUS_ENGLISH.pdf (SHA-256 `6fcd911382f09264…`)

| Course | University | District | Dataset | PDF | Page | Column found by | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| BIOLOGICAL SCIENCE | University of Jaffna | Anuradhapura | 0.8312 | 0.8312 | 2 | header | match |
| LAW | University of Peradeniya | Batticaloa | 1.7476 | 1.7476 | 4 | header | match |
| BIOSYSTEMS TECHNOLOGY (BST) | Uva Wellassa University of Sri Lanka | Kandy | 1.2584 | 1.2584 | 8 | header | match |
| INFORMATION AND COMMUNICATION TECHNOLOGY (ICT) | University of Vavuniya, Sri Lanka | Jaffna | 0.1202 | 0.1202 | 6 | column order | match |
| ARCHITECTURE | University of Moratuwa | Matale | 1.0819 | 1.0819 | 5 | column order | match |
| MEDICINE | University of Kelaniya | Monaragala | 1.8625 | 1.8625 | 1 | header | match |
| PHARMACY | University of Jaffna | Matara | 1.3540 | 1.3540 | 6 | header | match |
| EXPORT AGRICULTURE | Uva Wellassa University of Sri Lanka | Ratnapura | 0.7519 | 0.7519 | 7 | header | match |
| SOFTWARE ENGINEERING | Sabaragamuwa University of Sri Lanka | Monaragala | 0.8830 | 0.8830 | 6 | header | match |
| SPEECH AND HEARING SCIENCES | University of Kelaniya | Matale | 1.0531 | 1.0531 | 7 | header | match |
| ARTS | South Eastern University of Sri Lanka | Kalutara | NQC | NQC | 4 | header | match |
| ENGINEERING TECHNOLOGY (ET) | Sabaragamuwa University of Sri Lanka | Galle | 1.5156 | 1.5156 | 8 | header | match |
| PHYSICAL SCIENCE | University of Kelaniya | Ratnapura | 0.7872 | 0.7872 | 3 | header | match |
| APPLIED SCIENCES (PHY.SC) | Wayamba University of Sri Lanka | Jaffna | NQC | NQC | 3 | header | match |
| ENGINEERING TECHNOLOGY (ET) | University of Ruhuna | Monaragala | 1.5448 | 1.5448 | 8 | header | match |
| ENGINEERING TECHNOLOGY (ET) | University of Colombo | Polonnaruwa | NQC | NQC | 8 | header | match |
| BIOLOGICAL SCIENCE | University of Colombo | Kalutara | 1.4049 | 1.4049 | 1 | header | match |
| APPLIED SCIENCES (PHY.SC) | Wayamba University of Sri Lanka | Badulla | 0.5997 | 0.5997 | 3 | header | match |
| DRAMA & THEATRE | University of the Visual & Performing Arts | Kurunegala | 0.4539 | 0.4539 | 9 | header | match |
| COMPUTER SCIENCE | University of Kelaniya | Ampara | NQC | NQC | 2 | header | match |

## 2018/19: G.C.E. (A/L) Examination held in August, 2018

PDF: https://www.ugc.ac.lk/downloads/admissions/cutoff_2019/COP_2018_2019-ENGLISH.pdf (SHA-256 `c0f4f4f254e82d41…`)

| Course | University | District | Dataset | PDF | Page | Column found by | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VETERINARY SCIENCE | University of Peradeniya | Kegalle | 1.7063 | 1.7063 | 1 | header | match |
| PHYSICAL SCIENCE | University of Colombo | Ratnapura | 1.4248 | 1.4248 | 2 | header | match |
| FOOD SCIENCE & TECHNOLOGY | University of Sri Jayewardenepura | Kegalle | 1.7290 | 1.7290 | 1 | header | match |
| TRANSLATION STUDIES | Sabaragamuwa University of Sri Lanka | Matara | NQC | NQC | 8 | header | match |
| PHARMACY | University of Ruhuna | Matara | 1.6290 | 1.6290 | 5 | header | match |
| BIOLOGICAL SCIENCE | University of Ruhuna | Polonnaruwa | NQC | NQC | 1 | header | match |
| NURSING | University of Colombo | Nuwara Eliya | 1.3095 | 1.3095 | 5 | header | match |
| VISUAL & TECHNOLOGICAL ARTS | Swami Vipulananda Institute of Aesthetic Studies | Gampaha | NQC | NQC | 8 | header | match |
| MEDICINE | University of Jaffna | Kalutara | NQC | NQC | 1 | header | match |
| APPLIED SCIENCES (PHY.SC) | Trincomalee Campus, Eastern University, Sri Lanka | Matara | NQC | NQC | 3 | header | match |
| APPLIED SCIENCES (PHY.SC) | Sabaragamuwa University of Sri Lanka | Kandy | 1.1608 | 1.1608 | 2 | header | match |
| MANAGEMENT STUDIES (TV) - A [Commerce Stream] | University of Vavuniya, Sri Lanka | Vavuniya | 1.2679 | 1.2679 | 4 | column order | match |
| COMMERCE | University of Sri Jayewardenepura | Anuradhapura | 1.6267 | 1.6267 | 3 | header | match |
| ENGINEERING | University of Sri Jayewardenepura | Jaffna | 1.7517 | 1.7517 | 2 | header | match |
| PROJECT MANAGEMENT | University of Vavuniya, Sri Lanka | Nuwara Eliya | 1.3512 | 1.3512 | 8 | header | match |
| BIOLOGICAL SCIENCE | University of Colombo | Colombo | 1.6631 | 1.6631 | 1 | header | match |
| TRANSLATION STUDIES | Sabaragamuwa University of Sri Lanka | Matale | 1.2330 | 1.2330 | 8 | header | match |
| BUSINESS SCIENCE | University of Moratuwa | Kurunegala | 1.4428 | 1.4428 | 5 | header | match |
| MANAGEMENT | University of Peradeniya | Mullaitivu | 1.5959 | 1.5959 | 3 | header | match |
| FOOD PRODUCTION & TECHNOLOGY MANAGEMENT | Wayamba University of Sri Lanka | Monaragala | 1.2731 | 1.2731 | 6 | column order | match |

## 2016/17: G.C.E. (A/L) Examination 2016

PDF: https://www.ugc.ac.lk/downloads/admissions/cutoff_2017/COP_2016_2017-ENGLISH.pdf (SHA-256 `d6a4de12e0e3e5b2…`)

| Course | University | District | Dataset | PDF | Page | Column found by | Result |
| --- | --- | --- | --- | --- | --- | --- | --- |
| INFORMATION COMMUNICATION TECHNOLOGY | University of Kelaniya | Kandy | 1.6658 | 1.6658 | 8 | column order | match |
| APPLIED SCIENCES (PHY.SC) | Wayamba University of Sri Lanka | Galle | 1.0166 | 1.0166 | 3 | header | match |
| FOOD SCIENCE & TECHNOLOGY | University of Sri Jayewardenepura | Monaragala | NQC | NQC | 1 | header | match |
| INFORMATION COMMUNICATION TECHNOLOGY | University of Sri Jayewardenepura | Vavuniya | NQC | NQC | 8 | column order | match |
| AGRICULTURE | Eastern University, Sri Lanka | Puttalam | 0.8724 | 0.8724 | 1 | header | match |
| MEDICINE | Eastern University, Sri Lanka | Monaragala | 1.5058 | 1.5058 | 1 | header | match |
| ENGINEERING | South Eastern University of Sri Lanka | Trincomalee | 1.4757 | 1.4757 | 2 | header | match |
| APPLIED SCIENCES (PHY.SC) | University of Vavuniya, Sri Lanka | Polonnaruwa | 0.6196 | 0.6196 | 3 | header | match |
| ARTS (SAB) - B [Commerce Stream] | Sabaragamuwa University of Sri Lanka | Monaragala | 1.3661 | 1.3661 | 4 | header | match |
| APPLIED SCIENCES (BIO.SC) | Sabaragamuwa University of Sri Lanka | Mannar | NQC | NQC | 2 | header | match |
| TOURISM & HOSPITALITY MANAGEMENT | Sabaragamuwa University of Sri Lanka | Badulla | NQC | NQC | 6 | header | match |
| PHYSICAL SCIENCE | Eastern University, Sri Lanka | Anuradhapura | 0.6884 | 0.6884 | 2 | header | match |
| MEDICAL LABORATORY SCIENCES | University of Ruhuna | Kandy | 1.7641 | 1.7641 | 6 | header | match |
| BIOLOGICAL SCIENCE | University of Peradeniya | Badulla | 1.5511 | 1.5511 | 1 | header | match |
| ARTS | University of Kelaniya | Galle | 1.3877 | 1.3877 | 4 | header | match |
| COMMERCE | University of Kelaniya | Kalutara | 1.5329 | 1.5329 | 3 | header | match |
| PHARMACY | University of Ruhuna | Nuwara Eliya | NQC | NQC | 6 | header | match |
| PHARMACY | University of Sri Jayewardenepura | Nuwara Eliya | NQC | NQC | 6 | header | match |
| MANAGEMENT | Eastern University, Sri Lanka | Monaragala | 1.3611 | 1.3611 | 3 | header | match |
| PHYSICAL SCIENCE | University of Peradeniya | Anuradhapura | 1.3800 | 1.3800 | 2 | header | match |
