<!-- Page 1 -->

![logo: Sigenergy]

# **Sigenergy**
# **Modbus Protocol**

![icon: Sigenergy logo mark]

**Version: V2.7**

**Release date: 2025-05-23**

![map: World map made of teal dots]

---

<!-- Page 2 -->

<page_header>![logo: Sigenergy] | Modbus Protocol</page_header>

# **Copyright Notice**

Copyright© 2023 Sigenergy Technology Co., Ltd. All Rights Reserved.

Description in this document may contain predictive statements regarding financial and operating results, product portfolio, new technology, configurations and features of product. Several factors could cause difference between actual results and those expressed or implied in the predictive statements. Therefore, description in this document is provided for reference purpose only and constitutes neither an offer nor an acceptance. Sigenergy Technology Co., Ltd. may change the information at any time without notice.

![logo: Sigenergy]

and other Sigenergy trademarks are owned by Sigenergy Technology Co., Ltd.

All trademarks and registered trademarks in this document belong to their owners.

---

<!-- Page 3 -->

# **Contents**
<table><tr><td>1. Introduction</td><td>1</td></tr><tr><td>2. Applicable Model</td><td>2</td></tr><tr><td>3. Communication Interface</td><td>3</td></tr><tr><td>3.1 RS485</td><td>3</td></tr><tr><td>3.2 Fast Ethernet/WLAN/Optical fiber/4G</td><td>3</td></tr><tr><td>3.3 Fast Ethernet/WLAN/Optical fiber/4G*</td><td>4</td></tr><tr><td>4. Technical Terms</td><td>5</td></tr><tr><td>4.1 Technical item name specification:</td><td>5</td></tr><tr><td>4.2 Interaction timeout</td><td>6</td></tr><tr><td>4.3 Alarm severity level definition</td><td>7</td></tr><tr><td>5. Register Address Definition</td><td>7</td></tr><tr><td>5.1 Plant running information address definition (read-only register)</td><td>7</td></tr><tr><td>5.2 Plant parameter setting address definition (holding register)</td><td>15</td></tr><tr><td>5.3 Hybrid inverter running information address definition (read-only<br/>register)</td><td>18</td></tr><tr><td>5.4 Hybrid inverter parameter setting address definition (holding<br/>register)</td><td>24</td></tr><tr><td>5.5 AC-Charger running information address definition (read-only<br/>register)</td><td>25</td></tr><tr><td>5.6 AC-Charger parameter setting address definition (holding register)</td><td>25</td></tr><tr><td>6. Modbus Protocol Command Overview</td><td>26</td></tr></table>

---

<!-- Page 4 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>6.1 Function code</td><td>27</td></tr><tr><td>6.1.1 Read Read-only Register</td><td>27</td></tr><tr><td>6.1.2 Read Holding Register</td><td>28</td></tr><tr><td>6.1.3 Write a single Register</td><td>29</td></tr><tr><td>6.1.4 Write multiple Registers</td><td>30</td></tr><tr><td>6.2 Exception code</td><td>31</td></tr><tr><td>Appendix 1 Running state</td><td>32</td></tr><tr><td>Appendix 2 PCS alarm code -- 1</td><td>32</td></tr><tr><td>Appendix 3 PCS alarm code -- 2</td><td>33</td></tr><tr><td>Appendix 4 ESS alarm code</td><td>34</td></tr><tr><td>Appendix 5 Gateway alarm code</td><td>35</td></tr><tr><td>Appendix 6 Remote EMS control mode</td><td>35</td></tr><tr><td>Appendix 7 AC-Charger system state</td><td>36</td></tr><tr><td>Appendix 8 AC-Charger alarm code -- 1</td><td>37</td></tr><tr><td>Appendix 9 AC-Charger alarm code -- 2</td><td>37</td></tr><tr><td>Appendix 10 AC-Charger alarm code -- 3</td><td>38</td></tr><tr><td>Appendix 11 DC-Charger alarm code</td><td>38</td></tr></table>

---

<!-- Page 5 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><th><strong>Version</strong></th><th><strong>Date</strong></th><th><strong>Change Description</strong></th></tr><tr><td>V1.0-V1.8</td><td>2023-08-15<br/>to<br/>2024-08-05</td><td>Added description for interaction timeout.<br/>Supporting plant-wide power control.<br/>Added definition for alarm severity.<br/>Added a few phase power related registers and mode controlling registers.<br/>Added DC Charger related registers.<br/>Modified and added a few remote EMS and ESS control related registers.<br/>Added description of using different Modbus slave address querying different devices or power plant.</td></tr><tr><td>V2.0</td><td>2024-10-14</td><td>Added AC-Charger model and it’s related registers.<br/>Added AC-Charger related system state and alarm appendix.<br/>Added DC-Charger related alarm appendix.<br/>Modified appendix names.<br/>Modified descriptions of RTU frame and PDU examples in chapter 6.</td></tr><tr><td>V2.1</td><td>2024-10-30</td><td>Added “Applicable model abbreviation” definition.<br/>Added applicable model columns in chapter 5.<br/>Added descriptions for communication interfaces.<br/>Added PV related registers. Modified alarm code names.</td></tr><tr><td>V2.2</td><td>2024-11-28</td><td>Added description for plant broadcast address.<br/>Added inverter level power control related registers.<br/>Modified plant parameter registers.</td></tr><tr><td>V2.3</td><td>2024-12-09</td><td>Added new applicable models.</td></tr><tr><td>V2.4</td><td>2025-02-05</td><td>Modified a few inverter’s registers.</td></tr></table>

---

<!-- Page 6 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>V2.5</td><td>2025-02-19</td><td>Added a few plant ESS related registers, two grid point and two PCS power control registers.<br/>Modified comments of a few holding registers.<br/>Added a few hybrid inverter battery temperature and voltage-related registers.</td></tr><tr><td>V2.6</td><td>2025-03-31</td><td>Added plant running info registers:plant PV total generation, Total load daily consumption, Total load consumption(30088-30094); Smart load 1-24 total consumption (30098-30144); smart load 1-24 power(30146-30192);<br/>Added plant parameter setting registers:[ESS] backup SOC, charge cut-off SOC and discharge cut-off SOC(40046 - 40048);<br/>Added hybrid inverter running info registers: ower adjustment related registers feedback value (30613-30619); PV daily generation and PV total generation (31509-31511).</td></tr><tr><td>V2.7</td><td>2025-05.23</td><td>Added plant running info registers: Third party inverter power(30194), Cumulative Energy Interface(30196-30268);<br/>Added an enumeration to register EMS working mode(30003): “5: Full Feed-in to Grid” and “9: Custom”<br/>Deleted hybrid inverter setting parameter: Grid code(40501)<br/>Appendix1 “Running state” added an enumeration: Environmental Abnormality 0x07</td></tr></table>

---

<!-- Page 7 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

# **1. Introduction**

This Modbus protocol complies the standard Modbus Application protocol specification. The physical media is multiple, such as RS485, Fast Ethernet, WLAN, Optical fiber and 4G. The figure below shows a simple host-slave mode in Modbus protocol.

Specifically, in a inverter-consisted power plant, to request information or control an individual devices, Modbus frames should be sent to the corresponding device’s Modbus slave address, which must be set to a unique value among a inverter-consisted power plant in App. To request plant information or control plant behavior, Modbus frames should be sent to Modbus slave address 247, known as the **“plant address”**. To control plant behavior and to not receive Modbus reply, Modbus frames should be sent to Modbus slave address 0, known as the **“plant broadcast address”**.

![flow_chart: Host-slave mode diagram]

---

<!-- Page 8 -->

<page_header>![logo: Sигenergy] | Modbus Protocol</page_header>

# **2. Applicable Model**

Table 2-1 lists the machine models applicable to this protocol. Each applicable model abbreviation in the table represents all the machine models listed to its right. In Chapter 5, "Register Address Definition," each register corresponds to a specific applicable model abbreviation, indicating that the register can only be read or written by the machine models the abbreviation represents.

### Table 2-1 Applicable models
<table><tr><th>Applicable model abbreviation</th><th>Model</th><th>Note</th></tr><tr><td>Hybrid Inv.</td><td>SigenStor EC (3.0, 3.6, 4.0, 4.6, 5.0, 6.0, 8.0, 10.0, 12.0) SP series</td><td>MPPT count: 2-4<br/>PV count: 2-4</td></tr><tr><td></td><td>Sigen Hybrid (3.0, 3.6, 4.0, 4.6, 5.0, 6.0) SP</td><td>MPPT count: 2-4<br/>PV count: 2-4</td></tr><tr><td></td><td>Sigen Hybrid (5.0, 6.0, 8.0, 10.0, 12.0, 15.0, 17.0, 20.0, 25.0, 30.0) TP series</td><td>MPPT count: 2-4<br/>PV count: 2-4</td></tr><tr><td></td><td>SigenStor EC (5.0, 6.0, 8.0, 10.0, 12.0, 15.0, 17.0, 20.0, 25.0, 30.0) TP/TPLV series</td><td>MPPT count: 2-4<br/>PV count: 2-4</td></tr><tr><td></td><td>Sigen PV (50, 60, 80, 100, 110, 125)M1-HYA series</td><td>MPPT count: 4-8<br/>PV count: 8-16</td></tr><tr><td></td><td>PG Controller (3.8, 4.8, 5.7, 7.6, 9.6, 11.4) series</td><td>MPPT count: 2-4<br/>PV count: 2-4</td></tr><tr><td>EVAC</td><td>Sigen EVAC (7, 11, 22) 4G T2 WH</td><td>/</td></tr><tr><td></td><td>Sigen EVAC (7, 11, 22) 4G T2SH WH</td><td>/</td></tr><tr><td></td><td>PG EVAC (9.6, 11.5) series</td><td>/</td></tr><tr><td>PV Inv.</td><td>Sigen PV Max (3.0, 3.6, 4.0, 4.6, 5.0, 6.0) SP</td><td>MPPT count: 2-4<br/>PV count: 2-4</td></tr><tr><td></td><td>Sigen PV Max (5.0, 6.0, 8.0, 10.0, 12.0, 15.0, 17.0, 20.0, 25.0) TP</td><td>MPPT count: 2-4<br/>PV count: 2-4</td></tr><tr><td></td><td>Sigen PV (50, 60, 75, 80, 99.9, 100, 110, 125)M1 series</td><td>MPPT count: 4-8<br/>PV count: 8-16</td></tr></table>

<page_footer><page_number>2</page_number> / 39</page_footer>

---

<!-- Page 9 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

# **3. Communication Interface**

## **3.1 RS485**

For applicable model abbreviation type "EVAC" devices, the interface described in this section is not supported.

For applicable model abbreviation type "Hybrid Inv." and “PV Inv.” devices, third-party controllers only need to connect to one device in the power plant through the interface (RS485) described in this section and can read or write registers of all devices within the power plant (with different modbus slave addresses). The power plant can consist of multiple parallel-connected "Hybrid Inv." or “PV Inv.” devices.

### Table 3-1 RS485 interface description
<table><tr><th>Parameter</th><th>Description</th></tr><tr><td>Transfer mode</td><td>RTU mode</td></tr><tr><td>Communication mode</td><td>Half duplex</td></tr><tr><td>Baud rate</td><td>9600bps(default)</td></tr><tr><td>Start bit</td><td>1</td></tr><tr><td>Data bit</td><td>8</td></tr><tr><td>Check bit</td><td>None</td></tr><tr><td>Stop bit</td><td>1</td></tr></table>

## **3.2 Fast Ethernet/WLAN/Optical fiber/4G**

For applicable model abbreviation type "Hybrid Inv." and “PV Inv.” devices,

<page_footer><page_number>3</page_number> / 39</page_footer>

---

<!-- Page 10 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

third-party controllers only need to connect to one device in the power plant through the interface described in this section and can read or write registers of all devices within the power plant (with different modbus slave addresses). The power plant can consist of multiple parallel-connected "Hybrid Inv." or "PV Inv." devices.

For applicable model abbreviation type "EVAC" device, it must be connected to a "Hybrid Inv." or "PV Inv." device. Third-party controllers have to connect to the "Hybrid Inv." or "PV Inv." device using the interface described in this section to access registers of the "EVAC" device.

### Table 3-2 Fast Ethernet/WLAN/Optical fiber/4G interface description
<table><tr><th>Parameter</th><th>Description</th></tr><tr><td>Transfer mode</td><td>TCP mode</td></tr><tr><td>Communication mode</td><td>Full duplex</td></tr><tr><td>Link layer Mode</td><td>TCP Server</td></tr><tr><td>Application layer Mode</td><td>Slave</td></tr><tr><td>Port</td><td>502</td></tr></table>

## **3.3 Fast Ethernet/WLAN/Optical fiber/4G**\*

For applicable model abbreviation type "Hybrid Inv." and "PV Inv." devices, third-party controllers only need to connect to one device in the power plant through the interface described in this section and can read or write registers of all devices within the power plant (with different modbus slave addresses). The power plant can consist of multiple parallel-connected "Hybrid Inv." or "PV

<page_footer><page_number>4</page_number> / 39</page_footer>

---

<!-- Page 11 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

Inv.” devices.

For applicable model abbreviation type “EVAC” device, it must be connected to a "Hybrid Inv." or “PV Inv.” device. Third-party controllers have to connect to the "Hybrid Inv." or “PV Inv.” device using the interface described in this section to access registers of the “EVAC” device.

### Table 3-3 Fast Ethernet/WLAN/Optical fiber/4G interface description
<table><tr><th>Parameter</th><th>Description</th></tr><tr><td>Transfer mode</td><td>TCP mode</td></tr><tr><td>Communication mode</td><td>Full duplex</td></tr><tr><td>Link layer Mode</td><td>TCP Client</td></tr><tr><td>Application layer Mode</td><td>Slave</td></tr><tr><td>Port</td><td>custom</td></tr></table>

\*Note :To be specific, if 4G is the only physical communication media, the protocol then only supports one inverter device to connect the third party cloud as a client.

# **4. Technical Terms**

## **4.1 Technical item name specification:**

### Table 4-1 Technical item description
<table><tr><th>Item</th><th>Description</th></tr><tr><td>Host</td><td>The one that initiates an application request is referred<br/>to the host</td></tr><tr><td>Slave</td><td>The one that responds to an application request is<br/>referred to the slave</td></tr><tr><td><strong>Access plant address</strong></td><td><strong>247</strong></td></tr><tr><td><strong>Plant broadcast address</strong></td><td><strong>0</strong></td></tr></table>

<page_footer><page_number>5</page_number> / 39</page_footer>

---

<!-- Page 12 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>Slave address range</td><td>1-246</td></tr><tr><td>U16</td><td>Unsigned integer of 16-bit</td></tr><tr><td>U32</td><td>Unsigned integer of 32-bit</td></tr><tr><td>U64</td><td>Unsigned integer of 64-bit</td></tr><tr><td>S16</td><td>Signed integer of 16-bit</td></tr><tr><td>S32</td><td>Signed integer of 32-bit</td></tr><tr><td>STRING</td><td>Character string in ASCII</td></tr><tr><td>RO</td><td>Read only, only support 0x04 command</td></tr><tr><td>WO</td><td>Write only, only support 0x06 command</td></tr><tr><td>RW</td><td>Read and write, support 0x04、0x06、0x10 command</td></tr></table>

## **4.2 Interaction timeout**

A communication process following the Modbus protocol should always be stared by a host.

### **Minimum Request period : 1000 ms**

After sending an unicast request, before receiving a respond from the slave device, the host should wait for up to 1000ms to send a new unicast request to the slave device. If no respond is received from the slave device after waiting for 1000 ms, the host should regard this request as a timeout. In poor network conditions or when using extra-long RS485 connections, it may be necessary to appropriately increase the minimum request period.

**Plant broadcast address:**

<page_footer><page_number>6</page_number> / 39</page_footer>

---

<!-- Page 13 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

When the host sends a broadcast request to Modbus slave address 0, the devices will perform but will not reply Modbus frame.

## **4.3 Alarm severity level definition**

There are only two levels of alarms, and their definitions are as follows:

**Critical Alarm:** The external environment does not meet the operating conditions for the device, or a serious device fault has occurred. The device will enter fault mode and stop operating. The alarm can be automatically cleared once the external conditions or the device fault is resolved.

**General Alarm:** Due to minor faults either in the external environment or within the device, the device can still operate normally or at a reduced capacity. The alarm can be automatically cleared once the external conditions or the device fault is resolved.

## **5. Register Address Definition**

### **5.1 Plant running information address definition (read-only register)**

The registers below can only be accessed by slave address 247, namely “plant address”. To obtain power plant data, inquiries should be send to address 247.

Table 5-1 Plant running information address definition
<table><tr><th>No.</th><th>Name</th><th>Add.</th><th>QTY</th><th>Per m.</th><th>Data Type</th><th>Gain</th><th>Unit</th><th>Hybrid Inv,</th><th>PV inv.</th><th>Comment</th></tr></table>

<page_footer><page_number>7</page_number> / 39</page_footer>

---

<!-- Page 14 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>1</td><td>System time</td><td>30000</td><td>2</td><td>RO</td><td>U32</td><td>1</td><td>s</td><td>√</td><td>√</td><td>Epoch seconds</td></tr><tr><td>2</td><td>System time zone</td><td>30002</td><td>1</td><td>RO</td><td>S16</td><td>1</td><td>min</td><td>√</td><td>√</td><td></td></tr><tr><td>3</td><td>EMS work mode</td><td>30003</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>0: Max self consumption;<br/>1: AI Mode;<br/>2: TOU<br/>5: Full Feed-in to Grid<br/>7: Remote EMS mode<br/>9: Custom</td></tr><tr><td>4</td><td>[Grid Sensor]<br/>Status</td><td>30004</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>(gateway or meter<br/>connection status)<br/>0: not connected<br/>1: connected</td></tr><tr><td>5</td><td>[Grid sensor]<br/>Active power</td><td>30005</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td>Data collected from grid<br/>sensor at grid to system<br/>checkpoint;<br/>&gt;0 buy from grid; &lt;0 sell to<br/>grid</td></tr><tr><td>6</td><td>[Grid sensor]<br/>Reactive power</td><td>30007</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td>Data collected from grid<br/>sensor at grid to system<br/>checkpoint;</td></tr><tr><td>7</td><td>On/Off Grid status</td><td>30009</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td></td><td>0: on grid<br/>1: off grid (auto)<br/>2: off grid (manual)</td></tr><tr><td>8</td><td>Max active power</td><td>30010</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td>This is should be the base<br/>value of all active power<br/>adjustment actions</td></tr><tr><td>9</td><td>Max apparent<br/>power</td><td>30012</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td>This is should be the base<br/>value of all reactive power<br/>adjustment actions</td></tr><tr><td>10</td><td>[ESS] SOC</td><td>30014</td><td>1</td><td>RO</td><td>U16</td><td>10</td><td>%</td><td>√</td><td></td><td></td></tr><tr><td>11</td><td>Plant phase A<br/>active power</td><td>30015</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>12</td><td>Plant phase B<br/>active power</td><td>30017</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>13</td><td>Plant phase C<br/>active power</td><td>30019</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>14</td><td>Plant phase A<br/>reactive power</td><td>30021</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td></td></tr><tr><td>15</td><td>Plant phase B<br/>reactive power</td><td>30023</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td></td></tr></table>

<page_footer><page_number>8</page_number> / 39</page_footer>

---

<!-- Page 15 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>16</td><td>Plant phase C<br/>reactive power</td><td>30025</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td></td></tr><tr><td>17</td><td>General<br/>Alarm1</td><td>30027</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>If any hybrid inverter has<br/>alarm , then this alarm will<br/>be set accordingly. Refer to<br/>Appendix 2</td></tr><tr><td>18</td><td>General<br/>Alarm2</td><td>30028</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>If any hybrid inverter has<br/>alarm , then this alarm will<br/>be set accordingly.<br/>Refer to Appendix 3</td></tr><tr><td>19</td><td>General<br/>Alarm3</td><td>30029</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td></td><td>If any hybrid inverter has<br/>alarm , then this alarm will<br/>be set accordingly.<br/>Refer to Appendix 4</td></tr><tr><td>20</td><td>General<br/>Alarm4</td><td>30030</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>If any hybrid inverter has<br/>alarm , then this alarm will<br/>be set accordingly.<br/>Refer to Appendix 5</td></tr><tr><td>21</td><td>Plant active power</td><td>30031</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>22</td><td>Plant reactive<br/>power</td><td>30033</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td></td></tr><tr><td>23</td><td>Photovoltaic<br/>power</td><td>30035</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>24</td><td>[ESS] Power</td><td>30037</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td></td><td>&lt;0: discharging<br/>&gt;0: charging</td></tr><tr><td>25</td><td>Available max<br/>active power</td><td>30039</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td>Feed to the ac terminal.<br/>Count only the running<br/>inverters</td></tr><tr><td>26</td><td>Available min<br/>active power</td><td>30041</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td>Absorb from the ac<br/>terminal.<br/>Count only the running<br/>inverters</td></tr><tr><td>27</td><td>Available max<br/>reactive power</td><td>30043</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td>Feed to the ac terminal.<br/>Count only the running<br/>inverters</td></tr><tr><td>28</td><td>Available min<br/>reactive power</td><td>30045</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td>Absorb from the ac<br/>terminal.<br/>Count only the running<br/>inverters</td></tr><tr><td>29</td><td>[ESS]Available max<br/>charging power</td><td>30047</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td>Count only the running<br/>inverters</td></tr></table>

<page_footer><page_number>9</page_number> / 39</page_footer>

---

<!-- Page 16 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>30</td><td>[ESS]Available max<br/>discharging power</td><td>30049</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td>Count only the running<br/>inverters</td></tr><tr><td>31</td><td>Plant running state</td><td>30051</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>Refer to Appendix 1</td></tr><tr><td>32</td><td>[Grid sensor]<br/>Phase A active<br/>power</td><td>30052</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td>Data collected from grid<br/>sensor at grid to system<br/>checkpoint;<br/>&gt;0 buy from grid; &lt;0 sell to<br/>grid</td></tr><tr><td>33</td><td>[Grid sensor]<br/>Phase B active<br/>power</td><td>30054</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td>Data collected from grid<br/>sensor at grid to system<br/>checkpoint;<br/>&gt;0 buy from grid; &lt;0 sell to<br/>grid</td></tr><tr><td>34</td><td>[Grid sensor]<br/>Phase C active<br/>power</td><td>30056</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td>Data collected from grid<br/>sensor at grid to system<br/>checkpoint;<br/>&gt;0 buy from grid; &lt;0 sell to<br/>grid</td></tr><tr><td>35</td><td>[Grid sensor]<br/>Phase A reactive<br/>power</td><td>30058</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td>Data collected from grid<br/>sensor at grid to system<br/>checkpoint;</td></tr><tr><td>36</td><td>[Grid sensor]<br/>Phase B reactive<br/>power</td><td>30060</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td>Data collected from grid<br/>sensor at grid to system<br/>checkpoint;</td></tr><tr><td>37</td><td>[Grid sensor]<br/>Phase C reactive<br/>power</td><td>30062</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td>Data collected from grid<br/>sensor at grid to system<br/>checkpoint;</td></tr><tr><td>38</td><td>[ESS]Available max<br/>charging capacity</td><td>30064</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td></td><td>Count only the running<br/>inverters</td></tr><tr><td>39</td><td>[ESS]Available max<br/>discharging<br/>capacity</td><td>30066</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td></td><td>Count only the running<br/>inverters</td></tr><tr><td>40</td><td>[ESS] Rated<br/>charging power</td><td>30068</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td></td></tr><tr><td>41</td><td>[ESS] Rated<br/>discharging power</td><td>30070</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td></td></tr><tr><td>42</td><td>General<br/>Alarm5</td><td>30072</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td></td><td>If any hybrid inverter has<br/>alarm , then this alarm will<br/>be set accordingly.<br/>Refer to Appendix 11</td></tr></table>

<page_footer><page_number>10</page_number> / 39</page_footer>

---

<!-- Page 17 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>43</td><td>Reserved</td><td>30073</td><td>10</td><td>RO</td><td>N/A</td><td>N/A</td><td>N/A</td><td></td><td></td><td></td></tr><tr><td>44</td><td>[ESS] Rated energy<br/>capacity</td><td>30083</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td></td><td></td></tr><tr><td>45</td><td>[ESS] Charge<br/>Cut-Off SOC</td><td>30085</td><td>1</td><td>RO</td><td>U16</td><td>10</td><td>%</td><td>√</td><td></td><td></td></tr><tr><td>46</td><td>[ESS] Discharge<br/>Cut-Off SOC</td><td>30086</td><td>1</td><td>RO</td><td>U16</td><td>10</td><td>%</td><td>√</td><td></td><td></td></tr><tr><td>47</td><td>[ESS] SOH</td><td>30087</td><td>1</td><td>RO</td><td>U16</td><td>10</td><td>%</td><td>√</td><td></td><td>This value is the weighted<br/>average of the SOH of all<br/>ESS devices in the power<br/>plant, with each rated<br/>capacity as the weight.</td></tr><tr><td>48</td><td>Plant PV total<br/>generation</td><td>30088</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>49</td><td>Total load daily<br/>consumption</td><td>30092</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>50</td><td>Total load<br/>consumption</td><td>30094</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>51</td><td>[Smart load 1]<br/>Total consumption</td><td>30098</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>52</td><td>[Smart load 2]<br/>Total consumption</td><td>30100</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>53</td><td>[Smart load 3]<br/>Total consumption</td><td>30102</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>54</td><td>[Smart load 4]<br/>Total consumption</td><td>30104</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>55</td><td>[Smart load 5]<br/>Total consumption</td><td>30106</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>56</td><td>[Smart load 6]<br/>Total consumption</td><td>30108</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>57</td><td>[Smart load 7]<br/>Total consumption</td><td>30110</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>58</td><td>[Smart load 8]<br/>Total consumption</td><td>30112</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>59</td><td>[Smart load 9]<br/>Total consumption</td><td>30114</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>60</td><td>[Smart load 10]<br/>Total consumption</td><td>30116</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>61</td><td>[Smart load 11]<br/>Total consumption</td><td>30118</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>62</td><td>[Smart load 12]<br/>Total consumption</td><td>30120</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr></table>

<page_footer><page_number>11</page_number> / 39</page_footer>

---

<!-- Page 18 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>63</td><td>[Smart load 13]<br/>Total consumption</td><td>30122</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>64</td><td>[Smart load 14]<br/>Total consumption</td><td>30124</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>65</td><td>[Smart load 15]<br/>Total consumption</td><td>30126</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>66</td><td>[Smart load 16]<br/>Total consumption</td><td>30128</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>67</td><td>[Smart load 17]<br/>Total consumption</td><td>30130</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>68</td><td>[Smart load 18]<br/>Total consumption</td><td>30132</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>69</td><td>[Smart load 19]<br/>Total consumption</td><td>30134</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>70</td><td>[Smart load 20]<br/>Total consumption</td><td>30136</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>71</td><td>[Smart load 21]<br/>Total consumption</td><td>30138</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>72</td><td>[Smart load 22]<br/>Total consumption</td><td>30140</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>73</td><td>[Smart load 23]<br/>Total consumption</td><td>30142</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>74</td><td>[Smart load 24]<br/>Total consumption</td><td>30144</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>75</td><td>[Smart load 1]<br/>Power</td><td>30146</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>76</td><td>[Smart load 2]<br/>Power</td><td>30148</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>77</td><td>[Smart load 3]<br/>Power</td><td>30150</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>78</td><td>[Smart load 4]<br/>Power</td><td>30152</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>79</td><td>[Smart load 5]<br/>Power</td><td>30154</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>80</td><td>[Smart load 6]<br/>Power</td><td>30156</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>81</td><td>[Smart load 7]<br/>Power</td><td>30158</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>82</td><td>[Smart load 8]<br/>Power</td><td>30160</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>83</td><td>[Smart load 9]<br/>Power</td><td>30162</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr></table>

<page_footer><page_number>12</page_number> / 39</page_footer>

---

<!-- Page 19 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>84</td><td>[Smart load 10]<br/>Power</td><td>30164</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>85</td><td>[Smart load 11]<br/>Power</td><td>30166</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>86</td><td>[Smart load 12]<br/>Power</td><td>30168</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>87</td><td>[Smart load 13]<br/>Power</td><td>30170</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>88</td><td>[Smart load 14]<br/>Power</td><td>30172</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>89</td><td>[Smart load 15]<br/>Power</td><td>30174</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>90</td><td>[Smart load 16]<br/>Power</td><td>30176</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>91</td><td>[Smart load 17]<br/>Power</td><td>30178</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>92</td><td>[Smart load 18]<br/>Power</td><td>30180</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>93</td><td>[Smart load 19]<br/>Power</td><td>30182</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>94</td><td>[Smart load 20]<br/>Power</td><td>30184</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>95</td><td>[Smart load 21]<br/>Power</td><td>30186</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>96</td><td>[Smart load 22]<br/>Power</td><td>30188</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>97</td><td>[Smart load 23]<br/>Power</td><td>30190</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>98</td><td>[Smart load 24]<br/>Power</td><td>30192</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>99</td><td>Third Party inverter<br/>active power</td><td>30194</td><td>2</td><td>RO</td><td>I32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>100</td><td>Total generation of<br/>third party inverter</td><td>30196</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>101</td><td>Total charged<br/>energy of the ESS</td><td>30200</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>102</td><td>Total discharged<br/>energy of the ESS</td><td>30204</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>103</td><td>Total charged<br/>energy of the<br/>EVDC</td><td>30208</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>104</td><td>Total discharged<br/>energy of the</td><td>30212</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr></table>

<page_footer><page_number>13</page_number> / 39</page_footer>

---

<!-- Page 20 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><th></th><th>EVDC</th><th></th><th></th><th></th><th></th><th></th><th></th><th></th><th></th><th></th></tr><tr><td>105</td><td>Total imported<br/>energy</td><td>30216</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>106</td><td>Total exported<br/>energy</td><td>30220</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>107</td><td>Total energy<br/>output of<br/>oil-fueled<br/>generator</td><td>30224</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>108</td><td>Total energy<br/>consumption of<br/>common loads</td><td>30228</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td>New statistics interface,<br/>excluding EVAC and EVDC<br/>charged energy.</td></tr><tr><td>109</td><td>Total charged<br/>energy of the EVAC</td><td>30232</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td>New statistics interface,</td></tr><tr><td>110</td><td>Total generation of<br/>self PV</td><td>30236</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td>New statistics interface,<br/>excluding generation of<br/>third party inverter</td></tr><tr><td>111</td><td>Total generation of<br/>third party inverter</td><td>30240</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td>New statistics interface</td></tr><tr><td>112</td><td>Total charged<br/>energy of the ESS</td><td>30244</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td>New statistics interface</td></tr><tr><td>113</td><td>Total discharged<br/>energy of the ESS</td><td>30248</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td>New statistics interface</td></tr><tr><td>114</td><td>Total charged<br/>energy of the<br/>EVDC</td><td>30252</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td>New statistics interface</td></tr><tr><td>115</td><td>Total discharged<br/>energy of the<br/>EVDC</td><td>30256</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td>New statistics interface</td></tr><tr><td>116</td><td>Total imported<br/>energy</td><td>30260</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td>New statistics interface</td></tr><tr><td>117</td><td>Total exported<br/>energy</td><td>30264</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td>New statistics interface</td></tr><tr><td>118</td><td>Total energy<br/>output of<br/>oil-fueled<br/>generator</td><td>30268</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td>New statistics interface</td></tr></table>

\*Note :For the new energy-statistics interface (registers 30228~30268), after upgrading the device firmware to support this interface, the register values will reset to 0 and start fresh counting without inheriting historical data.

<page_footer>**<page_number>14</page_number> / 39**</page_footer>

---

<!-- Page 21 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

# **5.2 Plant parameter setting address definition (holding register)**

The registers below can only be accessed by slave address 0 or 247. To modify plant-level registers, send commands to address 0 or 247. When sending commands to address 0, the device will only execute and will not reply. When sending commands to address 247, the device will both execute and respond.

Note: Power control related registers not explicitly mentioned in the "Comment" will take effect only when the remote EMS control mode value is 0.

### Table 5-2 Plant parameter setting address definition
<table><tr><th>No.</th><th>Name</th><th>Add.</th><th>QTY</th><th>Perm.</th><th>Data Type</th><th>Gain</th><th>Unit</th><th>Hybrid Inv.</th><th>PV inv.</th><th>Comment</th></tr><tr><td>1</td><td>Start/Stop</td><td>40000</td><td>1</td><td>WO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>0: Stop<br/>1: Start</td></tr><tr><td>2</td><td>Active power fixed adjustment target value</td><td>40001</td><td>2</td><td>RW</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>3</td><td>Reactive power fixed adjustment target value</td><td>40003</td><td>2</td><td>RW</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td>Range: [-60.00 * base value ,60.00 * base value].<br/>Takes effect globally regardless of the EMS operating mode.</td></tr><tr><td>4</td><td>Active power percentage adjustment target value</td><td>40005</td><td>1</td><td>RW</td><td>S16</td><td>100</td><td>%</td><td>√</td><td>√</td><td>Range: [-100.00,100.00]</td></tr><tr><td>5</td><td>Q/S adjustment target value</td><td>40006</td><td>1</td><td>RW</td><td>S16</td><td>100</td><td>%</td><td>√</td><td>√</td><td>Range: [-60.00,60.00].<br/>Takes effect globally regardless of the EMS operating mode.</td></tr><tr><td>6</td><td>Power factor adjustment target value</td><td>40007</td><td>1</td><td>RW</td><td>S16</td><td>1000</td><td>N/A</td><td>√</td><td>√</td><td>Range: (-1, -0.8] U [0.8, 1].<br/>Grid Sensor needed.<br/>Takes effect globally regardless of the EMS operating mode.</td></tr><tr><td>7</td><td>Phase A active power fixed adjustment target value</td><td>40008</td><td>2</td><td>RW</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N</td></tr></table>

<page_footer><page_number>15</page_number> / 39</page_footer>

---

<!-- Page 22 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>8</td><td>Phase B active power fixed adjustment target value</td><td>40010</td><td>2</td><td>RW</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N</td></tr><tr><td>9</td><td>Phase C active power fixed adjustment target value</td><td>40012</td><td>2</td><td>RW</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N</td></tr><tr><td>10</td><td>Phase A reactive power fixed adjustment target value</td><td>40014</td><td>2</td><td>RW</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N</td></tr><tr><td>11</td><td>Phase B reactive power fixed adjustment target value</td><td>40016</td><td>2</td><td>RW</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N</td></tr><tr><td>12</td><td>Phase C reactive power fixed adjustment target value</td><td>40018</td><td>2</td><td>RW</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N</td></tr><tr><td>13</td><td>Phase A Active power percentage adjustment target value</td><td>40020</td><td>1</td><td>RW</td><td>S16</td><td>100</td><td>%</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N.<br/>Range: [-100.00,100.00]</td></tr><tr><td>14</td><td>Phase B Active power percentage adjustment target value</td><td>40021</td><td>1</td><td>RW</td><td>S16</td><td>100</td><td>%</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N.<br/>Range: [-100.00,100.00]</td></tr><tr><td>15</td><td>Phase C Active power percentage adjustment target value</td><td>40022</td><td>1</td><td>RW</td><td>S16</td><td>100</td><td>%</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N.<br/>Range: [-100.00,100.00]</td></tr><tr><td>16</td><td>Phase A Q/S fixed adjustment target value</td><td>40023</td><td>1</td><td>RW</td><td>S16</td><td>100</td><td>%</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N.<br/>Range: [-60.00,60.00]</td></tr><tr><td>17</td><td>Phase B Q/S fixed adjustment target value</td><td>40024</td><td>1</td><td>RW</td><td>S16</td><td>100</td><td>%</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N.<br/>Range: [-60.00,60.00]</td></tr><tr><td>18</td><td>Phase C Q/S fixed adjustment target value</td><td>40025</td><td>1</td><td>RW</td><td>S16</td><td>100</td><td>%</td><td>√</td><td></td><td>Valid only when output type is L1/L2/L3/N.<br/>Range: [-60.00,60.00]</td></tr><tr><td>19</td><td>Reserved</td><td>40026</td><td>3</td><td>RW</td><td>N/A</td><td>N/A</td><td>N/A</td><td></td><td></td><td></td></tr><tr><td>20</td><td>Remote EMS enable</td><td>40029</td><td>1</td><td>RW</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>0: disabled<br/>1: enabled<br/>When needed to control EMS remotely, this register needs to be enabled.<br/>When enabled, the plant’s EMS work mode (30003) will switch to remote EMS.</td></tr></table>

<page_footer><page_number>16</page_number> / 39</page_footer>

---

<!-- Page 23 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>21</td><td>Independent phase<br/>power control enable</td><td>40030</td><td>1</td><td>RW</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td></td><td>Valid only when output<br/>type is L1/L2/L3/N.<br/>To enable independent<br/>phase control, this<br/>parameter must be<br/>enabled.<br/>0: disabled<br/>1: enabled</td></tr><tr><td>22</td><td>Remote EMS control<br/>mode</td><td>40031</td><td>1</td><td>RW</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>Mode values’ definition<br/>refer to Appendix 6</td></tr><tr><td>23</td><td>ESS max charging limit</td><td>40032</td><td>2</td><td>RW</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td>[0, Rated ESS charging<br/>power].<br/>Takes effect when Remote<br/>EMS control mode (40031)<br/>is 3 or 4.</td></tr><tr><td>24</td><td>ESS max discharging<br/>limit</td><td>40034</td><td>2</td><td>RW</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td>[0, Rated ESS discharging<br/>power].<br/>Takes effect when Remote<br/>EMS control mode (40031)<br/>is 5 or 6.</td></tr><tr><td>25</td><td>PV max power limit</td><td>40036</td><td>2</td><td>RW</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td>Takes effect when Remote<br/>EMS control mode (40031)<br/>is 3, 4, 5 or 6.</td></tr><tr><td>26</td><td>[Grid Point]Maximum<br/>export limitation</td><td>40038</td><td>2</td><td>RW</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td>Grid Sensor needed.<br/>Takes effect globally<br/>regardless of the EMS<br/>operating mode.</td></tr><tr><td>27</td><td>[Grid Point] Maximum<br/>import limitation</td><td>40040</td><td>2</td><td>RW</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td>Grid Sensor needed.<br/>Takes effect globally<br/>regardless of the EMS<br/>operating mode.</td></tr><tr><td>28</td><td>PCS maximum export<br/>limitation</td><td>40042</td><td>2</td><td>RW</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td>Range:[0, 0xFFFFFFFF]。 With<br/>value 0xFFFFFFFF, register is<br/>not valid. In all other cases,<br/>Takes effect globally.</td></tr><tr><td>29</td><td>PCS maximum import<br/>limitation</td><td>40044</td><td>2</td><td>RW</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td>Range:[0, 0xFFFFFFFF]。 With<br/>value 0xFFFFFFFF, register is<br/>not valid. In all other cases,<br/>Takes effect globally.</td></tr><tr><td>30</td><td>[ESS]Backup SOC</td><td>40046</td><td>1</td><td>RW</td><td>U16</td><td>10</td><td>%</td><td>√</td><td></td><td>Range: [0,100.0]</td></tr><tr><td>31</td><td>[ESS] Charge Cut-Off<br/>SOC</td><td>40047</td><td>1</td><td>RW</td><td>U16</td><td>10</td><td>%</td><td>√</td><td></td><td>Range: [0,100.0]</td></tr></table>

<page_footer><page_number>17</page_number> / 39</page_footer>

---

<!-- Page 24 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>32</td><td>[ESS] Discharge Cut-Off<br/>SOC</td><td>40048</td><td>1</td><td>RW</td><td>U16</td><td>10</td><td>%</td><td>√</td><td></td><td>Range: [0,100.0]</td></tr></table>

## **5.3 Hybrid inverter running information address definition**

### **(read-only register)**

The registers below can only be accessed with a valid Hybrid inverter’s Modbus slave address (1-246). When using PV string related registers, please refer to the PV count listed in Tabel2-1 in Chapter 2, to ensure if the register is available.

### Table 5-3 Hybrid inverter running information address definition
<table><tr><th>No.</th><th>Name</th><th>Add.</th><th>QT<br/>Y</th><th>Per<br/>m.</th><th>Data<br/>Type</th><th>Gain</th><th>Unit</th><th>Hyb<br/>rid<br/>Inv,</th><th>PV<br/>inv.</th><th>Comment</th></tr><tr><td>1</td><td>Model type</td><td>30500</td><td>15</td><td>RO</td><td>STRING</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td></td></tr><tr><td>2</td><td>Serial number</td><td>30515</td><td>10</td><td>RO</td><td>STRING</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td></td></tr><tr><td>3</td><td>Machine firmware<br/>version</td><td>30525</td><td>15</td><td>RO</td><td>STRING</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td></td></tr><tr><td>4</td><td>Rated active power</td><td>30540</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>5</td><td>Max.<br/>apparent power</td><td>30542</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kVA</td><td>√</td><td>√</td><td></td></tr><tr><td>6</td><td>Max. active power</td><td>30544</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>7</td><td>Max.<br/>absorption power</td><td>30546</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td></td></tr><tr><td>8</td><td>Rated battery capacity</td><td>30548</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td></td><td></td></tr><tr><td>9</td><td>[ESS]Rated charge<br/>power</td><td>30550</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td></td></tr><tr><td>10</td><td>[ESS]Rated discharge<br/>power</td><td>30552</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td></td></tr><tr><td>11</td><td>Reserved</td><td>30554</td><td>12</td><td>RO</td><td>N/A</td><td>N/A</td><td>N/A</td><td></td><td></td><td></td></tr><tr><td>12</td><td>[ESS]Daily charge<br/>energy</td><td>30566</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td></td><td></td></tr></table>

<page_footer><page_number>18</page_number> / 39</page_footer>

---

<!-- Page 25 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>13</td><td>[ESS]Accumulated charge energy</td><td>30568</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td></td><td></td></tr><tr><td>14</td><td>[ESS]Daily discharge energy</td><td>30572</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td></td><td></td></tr><tr><td>15</td><td>[ESS]Accumulated discharge energy</td><td>30574</td><td>4</td><td>RO</td><td>U64</td><td>100</td><td>kWh</td><td>√</td><td></td><td></td></tr><tr><td>16</td><td>Running state</td><td>30578</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>Refer to Appendix 1</td></tr><tr><td>17</td><td>Max.active power adjustment value</td><td>30579</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>18</td><td>Min. active power adjustment value</td><td>30581</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td></td><td></td></tr><tr><td>19</td><td>Max. reactive power adjustment value fed to the ac terminal</td><td>30583</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td></td></tr><tr><td>20</td><td>Max. reactive power adjustment value absorbed from the ac terminal</td><td>30585</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td></td></tr><tr><td>21</td><td>Active power</td><td>30587</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>22</td><td>Reactive power</td><td>30589</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td></td></tr><tr><td>23</td><td>[ESS]Max. battery charge power</td><td>30591</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td></td></tr><tr><td>24</td><td>[ESS]Max. battery discharge power</td><td>30593</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td>√</td><td></td><td></td></tr><tr><td>25</td><td>[ESS]Available battery charge Energy</td><td>30595</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td></td><td></td></tr><tr><td>26</td><td>[ESS]Available battery discharge Energy</td><td>30597</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td></td><td></td></tr><tr><td>27</td><td>[ESS] Charge / discharge power</td><td>30599</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td></td><td></td></tr><tr><td>28</td><td>[ESS]Battery SOC</td><td>30601</td><td>1</td><td>RO</td><td>U16</td><td>10</td><td>%</td><td>√</td><td></td><td></td></tr><tr><td>29</td><td>[ESS]Battery SOH</td><td>30602</td><td>1</td><td>RO</td><td>U16</td><td>10</td><td>%</td><td>√</td><td></td><td></td></tr><tr><td>30</td><td>[ESS]Average cell temperature</td><td>30603</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>°C</td><td>√</td><td></td><td></td></tr><tr><td>31</td><td>[ESS] Average cell voltage</td><td>30604</td><td>1</td><td>RO</td><td>U16</td><td>1000</td><td>V</td><td>√</td><td></td><td></td></tr><tr><td>32</td><td>Alarm1</td><td>30605</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>Refer to Appendix 2</td></tr></table>

<page_footer><page_number>19</page_number> / 39</page_footer>

---

<!-- Page 26 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>33</td><td>Alarm2</td><td>30606</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>Refer to Appendix 3</td></tr><tr><td>34</td><td>Alarm3</td><td>30607</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td></td><td>Refer to Appendix 4</td></tr><tr><td>35</td><td>Alarm4</td><td>30608</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>Refer to Appendix 5</td></tr><tr><td>36</td><td>Alarm5</td><td>30609</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td></td><td>Refer to Appendix 11</td></tr><tr><td>37</td><td>Reserved</td><td>30610</td><td>3</td><td>RO</td><td>N/A</td><td>N/A</td><td>N/A</td><td></td><td></td><td></td></tr><tr><td>38</td><td>Active power fixed value<br/>adjustment feedback</td><td>30613</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>39</td><td>Reactive power fixed<br/>value adjustment<br/>feedback</td><td>30615</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kVar</td><td>√</td><td>√</td><td></td></tr><tr><td>40</td><td>Active power<br/>percentage adjustment<br/>feedback</td><td>30617</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>%</td><td>√</td><td>√</td><td></td></tr><tr><td>41</td><td>Reactive power Q/S<br/>adjustment feedback</td><td>30618</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>%</td><td>√</td><td>√</td><td></td></tr><tr><td>42</td><td>Power factor<br/>adjustment feedback</td><td>30619</td><td>1</td><td>RO</td><td>S16</td><td>1000</td><td>N/A</td><td>√</td><td>√</td><td></td></tr><tr><td>43</td><td>[ESS]Maximum battery<br/>(cluster) temperature</td><td>30620</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>°C</td><td>√</td><td></td><td></td></tr><tr><td>44</td><td>[ESS]Minimum battery<br/>(cluster) temperature</td><td>30621</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>°C</td><td>√</td><td></td><td></td></tr><tr><td>45</td><td>[ESS] Maximum battery<br/>(cluster) cell voltage</td><td>30622</td><td>1</td><td>RO</td><td>U16</td><td>1000</td><td>V</td><td>√</td><td></td><td></td></tr><tr><td>46</td><td>[ESS] Minimum battery<br/>(cluster) cell voltage</td><td>30623</td><td>1</td><td>RO</td><td>U16</td><td>1000</td><td>V</td><td>√</td><td></td><td></td></tr><tr><td>47</td><td>Rated grid voltage</td><td>31000</td><td>1</td><td>RO</td><td>U16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>48</td><td>Rated grid frequency</td><td>31001</td><td>1</td><td>RO</td><td>U16</td><td>100</td><td>Hz</td><td>√</td><td>√</td><td></td></tr><tr><td>49</td><td>Grid frequency</td><td>31002</td><td>1</td><td>RO</td><td>U16</td><td>100</td><td>Hz</td><td>√</td><td>√</td><td></td></tr><tr><td>50</td><td>[PCS] Internal<br/>temperature</td><td>31003</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>°C</td><td>√</td><td>√</td><td></td></tr><tr><td>51</td><td>Output type</td><td>31004</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>0: L/N<br/>1: L1/L2/L3<br/>2: L1/L2/L3/N<br/>3: L1/L2/N</td></tr></table>

<page_footer><page_number>20</page_number> / 39</page_footer>

---

<!-- Page 27 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>52</td><td>A-B line voltage</td><td>31005</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>V</td><td>√</td><td>√</td><td rowspan="3">Invalid when output type is L/N, L1/L2/N, or L1/L2/N</td></tr><tr><td>53</td><td>B-C line voltage</td><td>31007</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>V</td><td>√</td><td>√</td></tr><tr><td>54</td><td>C-A line voltage</td><td>31009</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>V</td><td>√</td><td>√</td></tr><tr><td>55</td><td>Phase A voltage</td><td>31011</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>V</td><td>√</td><td>√</td><td>When output type is L/N, refers to “Phase voltage”</td></tr><tr><td>56</td><td>Phase B voltage</td><td>31013</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>V</td><td>√</td><td>√</td><td rowspan="2">Invalid when output type is L/N, L1/L2/N, or L1/L2/N</td></tr><tr><td>57</td><td>Phase C voltage</td><td>31015</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>V</td><td>√</td><td>√</td></tr><tr><td>58</td><td>Phase A current</td><td>31017</td><td>2</td><td>RO</td><td>S32</td><td>100</td><td>A</td><td>√</td><td>√</td><td>When output type is L/N, refers to “Phase current”</td></tr><tr><td>59</td><td>Phase B current</td><td>31019</td><td>2</td><td>RO</td><td>S32</td><td>100</td><td>A</td><td>√</td><td>√</td><td rowspan="2">Invalid when output type is L/N, L1/L2/N, or L1/L2/N</td></tr><tr><td>60</td><td>Phase C current</td><td>31021</td><td>2</td><td>RO</td><td>S32</td><td>100</td><td>A</td><td>√</td><td>√</td></tr><tr><td>61</td><td>Power factor</td><td>31023</td><td>1</td><td>RO</td><td>U16</td><td>1000</td><td>N/A</td><td>√</td><td>√</td><td></td></tr><tr><td>62</td><td>PACK count</td><td>31024</td><td>1</td><td>RO</td><td>U16</td><td>1</td><td>N/A</td><td>√</td><td></td><td></td></tr><tr><td>63</td><td>PV string count</td><td>31025</td><td>1</td><td>RO</td><td>U16</td><td>1</td><td>N/A</td><td>√</td><td>√</td><td></td></tr><tr><td>64</td><td>MPPT count</td><td>31026</td><td>1</td><td>RO</td><td>U16</td><td>1</td><td>N/A</td><td>√</td><td>√</td><td></td></tr><tr><td>65</td><td>PV1 voltage</td><td>31027</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td>Please refer to the PV count listed in Tabel2-1 in chapter 2, to ensure if the register is available.</td></tr><tr><td>66</td><td>PV1 current</td><td>31028</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>67</td><td>PV2 voltage</td><td>31029</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>68</td><td>PV2 current</td><td>31030</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>69</td><td>PV3 voltage</td><td>31031</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>70</td><td>PV3 current</td><td>31032</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr></table>

<page_footer><page_number>21</page_number> / 39</page_footer>

---

<!-- Page 28 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>71</td><td>PV4 voltage</td><td>31033</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>72</td><td>PV4 current</td><td>31034</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>73</td><td>PV power</td><td>31035</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td>√</td><td></td></tr><tr><td>74</td><td>Insulation resistance</td><td>31037</td><td>1</td><td>RO</td><td>U16</td><td>1000</td><td>MΩ</td><td>√</td><td>√</td><td></td></tr><tr><td>75</td><td>Startup time</td><td>31038</td><td>2</td><td>RO</td><td>U32</td><td>1</td><td>s</td><td>√</td><td>√</td><td></td></tr><tr><td>76</td><td>Shutdown time</td><td>31040</td><td>2</td><td>RO</td><td>U32</td><td>1</td><td>s</td><td>√</td><td>√</td><td></td></tr><tr><td>77</td><td>PV5 voltage</td><td>31042</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td>Please refer to the PV<br/>count listed in Tabel2-1<br/>in chapter 2, to ensure<br/>if the register is<br/>available.</td></tr><tr><td>78</td><td>PV5 current</td><td>31043</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>79</td><td>PV6 voltage</td><td>31044</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>80</td><td>PV6 current</td><td>31045</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>81</td><td>PV7 voltage</td><td>31046</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>82</td><td>PV7 current</td><td>31047</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>83</td><td>PV8 voltage</td><td>31048</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>84</td><td>PV8 current</td><td>31049</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>85</td><td>PV8 current</td><td>31050</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>86</td><td>PV9 current</td><td>31051</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>87</td><td>PV10 voltage</td><td>31052</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>88</td><td>PV10 current</td><td>31053</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>89</td><td>PV11 voltage</td><td>31054</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>90</td><td>PV11 current</td><td>31055</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr></table>

<page_footer><page_number>22</page_number> / 39</page_footer>

---

<!-- Page 29 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>91</td><td>PV12 voltage</td><td>31056</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>92</td><td>PV12 current</td><td>31057</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>93</td><td>PV13 voltage</td><td>31058</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>94</td><td>PV13 current</td><td>31059</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>95</td><td>PV14 voltage</td><td>31060</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>96</td><td>PV14 current</td><td>31061</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>97</td><td>PV15 voltage</td><td>31062</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>98</td><td>PV15 current</td><td>31063</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>99</td><td>PV16 voltage</td><td>31064</td><td>1</td><td>RO</td><td>S16</td><td>10</td><td>V</td><td>√</td><td>√</td><td></td></tr><tr><td>100</td><td>PV16 current</td><td>31065</td><td>1</td><td>RO</td><td>S16</td><td>100</td><td>A</td><td>√</td><td>√</td><td></td></tr><tr><td>101</td><td>[DC Charger]<br/>Vehicle battery voltage</td><td>31500</td><td>1</td><td>RO</td><td>U16</td><td>10</td><td>V</td><td>√</td><td></td><td></td></tr><tr><td>102</td><td>[DC Charger]<br/>Charging current</td><td>31501</td><td>1</td><td>RO</td><td>U16</td><td>10</td><td>A</td><td>√</td><td></td><td></td></tr><tr><td>103</td><td>[DC Charger]<br/>Output power</td><td>31502</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td>√</td><td></td><td></td></tr><tr><td>104</td><td>[DC Charger]<br/>Vehicle SOC</td><td>31504</td><td>1</td><td>RO</td><td>U16</td><td>10</td><td>%</td><td>√</td><td></td><td></td></tr><tr><td>105</td><td>[DC Charger]<br/>Current charging<br/>capacity</td><td>31505</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td></td><td>Single time</td></tr><tr><td>106</td><td>[DC Charger]<br/>Current charging<br/>duration</td><td>31507</td><td>2</td><td>RO</td><td>U32</td><td>1</td><td>s</td><td>√</td><td></td><td>Single time</td></tr><tr><td>107</td><td>PV daily generation</td><td>31509</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr><tr><td>108</td><td>PV total generation</td><td>31511</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td>√</td><td>√</td><td></td></tr></table>

<page_footer><page_number>23</page_number> / 39</page_footer>

---

<!-- Page 30 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

# **5.4 Hybrid inverter parameter setting address definition (holding register)**

The registers below can only be accessed with a valid Hybrid inverter’s Modbus slave address (1-246).

### Table 5-4 Hybrid inverter parameter setting address definition
<table><tr><th>No.</th><th>Name</th><th>Add.</th><th>QTY</th><th>Perm.</th><th>Data Type</th><th>Gain</th><th>Unit</th><th>Hybrid Inv,</th><th>PV inv.</th><th>Comment</th></tr><tr><td>1</td><td>Start/Stop</td><td>40500</td><td>1</td><td>WO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td>√</td><td>0: Stop<br/>1: Start</td></tr><tr><td>2</td><td>Reserved</td><td>40501</td><td>1</td><td>RW</td><td>U16</td><td>N/A</td><td>N/A</td><td></td><td></td><td></td></tr><tr><td>3</td><td>[DC Charger]<br/>Start/Stop</td><td>41000</td><td>1</td><td>WO</td><td>U16</td><td>N/A</td><td>N/A</td><td>√</td><td></td><td>0: Start<br/>1: Stop</td></tr><tr><td>4</td><td>Remote EMS dispatch enable</td><td>41500</td><td>1</td><td>RW</td><td>U16</td><td>N/A</td><td>N/A</td><td></td><td>√</td><td>0: disabled<br/>1: enabled<br/>The enabled inverter only reacts on power control command from register: 41501, 41503, 41505, 41506, 40507。</td></tr><tr><td>5</td><td>Active power fixed value adjustment</td><td>41501</td><td>2</td><td>RW</td><td>S32</td><td>1000</td><td>kW</td><td></td><td>√</td><td></td></tr><tr><td>6</td><td>Reactive power fixed value adjustment</td><td>41503</td><td>2</td><td>RW</td><td>S32</td><td>1000</td><td>kVar</td><td></td><td>√</td><td></td></tr><tr><td>7</td><td>Active power percentage adjustment</td><td>41505</td><td>1</td><td>RW</td><td>S16</td><td>100</td><td>%</td><td></td><td>√</td><td></td></tr><tr><td>8</td><td>Reactive power Q/S adjustment</td><td>41506</td><td>1</td><td>RW</td><td>S16</td><td>100</td><td>%</td><td></td><td>√</td><td></td></tr><tr><td>9</td><td>Power factor adjustment</td><td>41507</td><td>1</td><td>RW</td><td>S16</td><td>1000</td><td>N/A</td><td></td><td>√</td><td></td></tr></table>

<page_footer><page_number>24</page_number> / 39</page_footer>

---

<!-- Page 31 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

## **5.5 AC-Charger running information address definition (read-only register)**

The registers below can only be accessed with a valid AC-Charger’s Modbus slave address (1-246). And are only applicable for “EVAC” devices.

### Table 5-5 AC-Charger running information address definition
<table><tr><th>No.</th><th>Name</th><th>Add.</th><th>QTY</th><th>Perm.</th><th>Data Type</th><th>Gain</th><th>Unit</th><th>Comment</th></tr><tr><td>1</td><td>System state</td><td>32000</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>System states according to IEC61851-1 definition. Refer to Appendix 7.</td></tr><tr><td>2</td><td>Total energy consumed</td><td>32001</td><td>2</td><td>RO</td><td>U32</td><td>100</td><td>kWh</td><td></td></tr><tr><td>3</td><td>Charging power</td><td>32003</td><td>2</td><td>RO</td><td>S32</td><td>1000</td><td>kW</td><td></td></tr><tr><td>4</td><td>Rated power</td><td>32005</td><td>2</td><td>RO</td><td>U32</td><td>1000</td><td>kW</td><td></td></tr><tr><td>5</td><td>Rated current</td><td>32007</td><td>2</td><td>RO</td><td>S32</td><td>100</td><td>A</td><td></td></tr><tr><td>6</td><td>Rated voltage</td><td>32009</td><td>1</td><td>RO</td><td>U16</td><td>10</td><td>V</td><td></td></tr><tr><td>7</td><td>AC-Charger input breaker rated current</td><td>32010</td><td>2</td><td>RO</td><td>S32</td><td>100</td><td>A</td><td></td></tr><tr><td>8</td><td>Alarm1</td><td>32012</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>Refer to Appendix 8</td></tr><tr><td>9</td><td>Alarm2</td><td>32013</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>Refer to Appendix 9</td></tr><tr><td>10</td><td>Alarm3</td><td>32014</td><td>1</td><td>RO</td><td>U16</td><td>N/A</td><td>N/A</td><td>Refer to Appendix 10</td></tr></table>

## **5.6 AC-Charger parameter setting address definition (holding register)**

The registers below can only be accessed with a valid AC-Charger’s modbus slave address (1-246). And are only applicable for “EVAC” devices.

### Table 5-6 AC-Charger parameter setting address definition
<table><tr><th>No.</th><th>Name</th><th>Add.</th><th>QTY</th><th>Perm.</th><th>Data Type</th><th>Gain</th><th>Unit</th><th>Comment</th></tr><tr><td>1</td><td>Start/Stop</td><td>42000</td><td>1</td><td>WO</td><td>U16</td><td>N/A</td><td>N/A</td><td>0: Start</td></tr></table>

<page_footer><page_number>25</page_number> / 39</page_footer>

---

<!-- Page 32 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td>1: Stop</td></tr><tr><td>2</td><td>Charger output<br/>current</td><td>42001</td><td>2</td><td>RW</td><td>U32</td><td>100</td><td>N/A</td><td>[6, X]<br/>X is the smaller<br/>value between the<br/>rated current and<br/>the AC-Charger<br/>input breaker rated<br/>current.</td></tr></table>

# **6. Modbus Protocol Command Overview**

## (1) MODBUS-RTU frame format

![drawing: ADU and PDU frame structure diagram]

<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave Address</td><td>1</td><td>Customized by user (1~247)</td></tr><tr><td>PDU</td><td>X</td><td>Described in chapter 6.1</td></tr><tr><td>Error Check</td><td>2</td><td>Crc16 check. It is worth pointing out that the<br/>byte order of CRC16 is the little-end mode</td></tr></table>

## (2) MODBUS-TCP frame format

![drawing: ADU and PDU frame structure diagram]

<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Transmission<br/>identifier</td><td>2</td><td>Matching identifier between a request<br/>frame and a response frame</td></tr><tr><td>Protocol type</td><td>2</td><td>0 = Modbus protocol</td></tr><tr><td>Data length</td><td>2</td><td>Follow-up data length</td></tr></table>

<page_footer><page_number>26</page_number> / 39</page_footer>

---

<!-- Page 33 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>Slave Address</td><td>1</td><td>Customized by user (1~247)</td></tr></table>

## **6.1 Function code**
<table><tr><th>Index</th><th>Function code</th><th>Description</th></tr><tr><td>1</td><td>0x03</td><td>Read Read-only Register(RO)</td></tr><tr><td>2</td><td>0x04</td><td>Read Holding Register(RW/WO)</td></tr><tr><td>3</td><td>0x06</td><td>Write a single Register</td></tr><tr><td>4</td><td>0x10</td><td>Write multiple Registers</td></tr></table>

### **6.1.1 Read Read-only Register**

Request
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>1~247</td></tr><tr><td>Function code</td><td>1 Byte</td><td>0x03</td></tr><tr><td>Starting address</td><td>2 Bytes</td><td>0x0000~0xFFFF</td></tr><tr><td>Quantity of registers</td><td>2 Bytes</td><td>1~124</td></tr></table>

Response
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>1~247</td></tr><tr><td>Function code</td><td>1 Byte</td><td>0x03</td></tr><tr><td>Byte count</td><td>1 Byte</td><td>2 x N</td></tr><tr><td>Register value</td><td>2 x N Bytes</td><td>N=Quantity of Registers</td></tr></table>

Error
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>1~247</td></tr><tr><td>Error code</td><td>1 Byte</td><td>0x83</td></tr><tr><td>Exception code</td><td>1 Byte</td><td>01 or 02 or 03 or 04</td></tr></table>

**Example PDU:** The following example contains only the slave address and the Protocol Data Unit (PDU). If using Modbus RTU mode, a CRC16 should be added at the end; if using Modbus TCP mode, an MBAP header should be added at the beginning.

**Example Meaning:** Read the *Rated active power* register of the hybrid inverter

<page_footer><page_number>27</page_number> / 39</page_footer>

---

<!-- Page 34 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

with Modbus slave address 1.

Host Query Command: 01 03 77 4C 00 02

Slave Normal Response: 01 03 04 00 00 61 A8

Slave Exception Response: 01 83 04

## **6.1.2 Read Holding Register**

### Request
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>1~247</td></tr><tr><td>Function code</td><td>1 Byte</td><td>0x04</td></tr><tr><td>Starting address</td><td>2 Bytes</td><td>0x0000~0xFFFF</td></tr><tr><td>Quantity of registers</td><td>2 Bytes</td><td>1~124</td></tr></table>

### Response
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>1~247</td></tr><tr><td>Function code</td><td>1 Byte</td><td>0x04</td></tr><tr><td>Byte count</td><td>1 Byte</td><td>2 x N</td></tr><tr><td>Register value</td><td>2 x N Bytes</td><td>N=Quantity of Registers</td></tr></table>

### Error
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>1~247</td></tr><tr><td>Error code</td><td>1 Byte</td><td>0x84</td></tr><tr><td>Exception code</td><td>1 Byte</td><td>01 or 02 or 03 or 04</td></tr></table>

**Example PDU:** The following example contains only the slave address and the Protocol Data Unit (PDU). If using Modbus RTU mode, a CRC16 should be added at the end; if using Modbus TCP mode, an MBAP header should be added at the beginning.

**Example Meaning:** Read the *Active power fixed adjustment target value* register of a power plant with Modbus slave address 247.

<page_footer><page_number>28</page_number> / 39</page_footer>

---

<!-- Page 35 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

Host Query Command: F7 04 9C 41 00 02

Slave Normal Response: F7 04 04 00 00 61 A8

Slave Exception Response: F7 83 04

## **6.1.3 Write a single Register**

### Request
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>0~247</td></tr><tr><td>Function code</td><td>1 Byte</td><td>0x06</td></tr><tr><td>Register address</td><td>2 Bytes</td><td>0x0000~0xFFFF</td></tr><tr><td>Register value</td><td>2 Bytes</td><td>0x0000~0xFFFF</td></tr></table>

### Response
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>1~247</td></tr><tr><td>Function code</td><td>1 Byte</td><td>0x06</td></tr><tr><td>Register address</td><td>2 Bytes</td><td>0x0000~0xFFFF</td></tr><tr><td>Register value</td><td>2 Bytes</td><td>0x0000~0xFFFF</td></tr></table>

### Error
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>1~247</td></tr><tr><td>Error code</td><td>1 Byte</td><td>0x86</td></tr><tr><td>Exception code</td><td>1 Byte</td><td>01 or 02 or 03 or 04</td></tr></table>

**Example PDU:** The following example contains only the slave address and the Protocol Data Unit (PDU). If using Modbus RTU mode, a CRC16 should be added at the end; if using Modbus TCP mode, an MBAP header should be added at the beginning.

**Example Meaning:** Write the *Grid code* register of the hybrid inverter with Modbus slave address 1.

Host Query Command: 01 06 9E 34 00 01

<page_footer><page_number>29</page_number> / 39</page_footer>

---

<!-- Page 36 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

Slave Normal Response: 01 06 9E 34 00 01

Slave Exception Response: 01 86 04

## **6.1.4 Write multiple Registers**

### Request
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>0~247</td></tr><tr><td>Function code</td><td>1 Byte</td><td>0x10</td></tr><tr><td>Starting address</td><td>2 Bytes</td><td>0x0000~0xFFFF</td></tr><tr><td>Quantity of registers</td><td>2 Bytes</td><td>1~123</td></tr><tr><td>Byte count</td><td>1 Byte</td><td>2 x N</td></tr><tr><td>Registers value</td><td>2 x N Bytes</td><td>N=Quantity of Registers</td></tr></table>

### Response
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>1~247</td></tr><tr><td>Function code</td><td>1 Byte</td><td>0x10</td></tr><tr><td>Starting address</td><td>2 Bytes</td><td>0x0000~0xFFFF</td></tr><tr><td>Quantity of registers</td><td>2 Bytes</td><td>1~123</td></tr></table>

### Error
<table><tr><th>Filed</th><th>Length(Bytes)</th><th>Description</th></tr><tr><td>Slave address</td><td>1 Byte</td><td>1~247</td></tr><tr><td>Error code</td><td>1 Byte</td><td>0x90</td></tr><tr><td>Exception code</td><td>1 Byte</td><td>01 or 02 or 03 or 04</td></tr></table>

**Example PDU:** The following example contains only the slave address and the Protocol Data Unit (PDU). If using Modbus RTU mode, a CRC16 should be added at the end; if using Modbus TCP mode, an MBAP header should be added at the beginning.

**Example Meaning:** Write the *Active power fixed adjustment target value* register of a power plant with Modbus slave address 247.

Host Query Command: F7 10 9C 41 00 02 04 00 00 61 A8

<page_footer><page_number>30</page_number> / 39</page_footer>

---

<!-- Page 37 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

Slave Normal Response: F7 10 9C 41 00 02

Slave Exception Response: F7 90 04

## **6.2 Exception code**
<table><tr><th>Code</th><th>Name</th><th>Meaning</th></tr><tr><td>0x01</td><td>ILLEGAL FUNCTION</td><td>The function code received in the query is not an allowable action for the server (or slave). This may be because the function code is only applicable to newer devices, and was not implemented in the unit selected. It could also indicate that the server (or slave) is in the wrong state to process a request of this type, for example because it is unconfigured and is being asked to return register values.</td></tr><tr><td>0x02</td><td>ILLEGAL DATA ADDRESS</td><td>The data address received in the query is not an allowable address for the server (or slave). More specifically, the combination of reference number and transfer length is invalid.</td></tr><tr><td>0x03</td><td>ILLEGAL DATA VALUE</td><td>A value contained in the query data field is not an allowable value for server (or slave). This indicates a fault in the structure of the remainder of a complex request, such as that the implied length is incorrect. It specifically does NOT mean that a data item submitted for storage in a register has a value outside the expectation of the application program, since the MODBUS protocol is unaware of the significance of any particular value of any particular register.</td></tr><tr><td>0x04</td><td>SLAVE DEVICE FAILURE</td><td>An unrecoverable error occurred while the server (or slave) was attempting to perform the requested action.</td></tr></table>

<page_footer><page_number>31</page_number> / 39</page_footer>

---

<!-- Page 38 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

# **Appendix 1 Running state**
<table><tr><th>Running State</th><th>Value</th></tr><tr><td>Standby</td><td>0x00</td></tr><tr><td>Running</td><td>0x01</td></tr><tr><td>Fault</td><td>0x02</td></tr><tr><td>Shutdown</td><td>0x03</td></tr><tr><td>Environmental Abnormality</td><td>0x07</td></tr></table>

# **Appendix 2 PCS alarm code -- 1**
<table><tr><th>Alarm Code</th><th>Alarm Description</th><th>Bit</th><th>Severity<br/><br/>Level</th></tr></table>

<page_footer><page_number>32</page_number> / 39</page_footer>

---

<!-- Page 39 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>1001</td><td>Software version mismatch</td><td>0</td><td>Critical</td></tr><tr><td>1002</td><td>Low insulation resistance</td><td>1</td><td>Critical</td></tr><tr><td>1003</td><td>Over-temperature</td><td>2</td><td>Critical</td></tr><tr><td>1004</td><td>Equipment fault</td><td>3</td><td>Critical</td></tr><tr><td>1005</td><td>System grounding fault</td><td>4</td><td>General</td></tr><tr><td>1006</td><td>PV string over-voltage</td><td>5</td><td>Critical</td></tr><tr><td>1007</td><td>PV string reversely connected</td><td>6</td><td>Critical</td></tr><tr><td>1008</td><td>PV string back-filling</td><td>7</td><td>Critical</td></tr><tr><td>1009</td><td>AFCI fault</td><td>8</td><td>Critical</td></tr><tr><td>1010</td><td>Grid power outage</td><td>9</td><td>Critical</td></tr><tr><td>1011</td><td>Grid over-voltage</td><td>10</td><td>Critical</td></tr><tr><td>1012</td><td>Grid under-voltage</td><td>11</td><td>Critical</td></tr><tr><td>1013</td><td>Grid over-frequency</td><td>12</td><td>Critical</td></tr><tr><td>1014</td><td>Grid under-frequency</td><td>13</td><td>Critical</td></tr><tr><td>1015</td><td>Grid voltage imbalance</td><td>14</td><td>Critical</td></tr><tr><td>1016</td><td>DC component of output current out<br/>of limit</td><td>15</td><td>Critical</td></tr></table>

# **Appendix 3 PCS alarm code -- 2**
<table><tr><th>Alarm Code</th><th>Alarm Description</th><th>Bit</th><th>Severity<br/><br/>Level</th></tr><tr><td>1017</td><td>Leak current out of limit</td><td>0</td><td>Critical</td></tr><tr><td>1018</td><td>Communication abnormal</td><td>1</td><td>General</td></tr></table>

<page_footer><page_number>33</page_number> / 39</page_footer>

---

<!-- Page 40 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>1019</td><td>System internal protection</td><td>2</td><td>Critical</td></tr><tr><td>1020</td><td>AFCI self-checking circuit fault</td><td>3</td><td>Critical</td></tr><tr><td>1021</td><td>Off-grid protection</td><td>4</td><td>Critical</td></tr><tr><td>1022</td><td>Manual operation protection</td><td>5</td><td>Critical</td></tr><tr><td>1024</td><td>Abnormal phase sequence</td><td>7</td><td>Critical</td></tr><tr><td>1025</td><td>Short circuit to PE</td><td>8</td><td>Critical</td></tr><tr><td>1026</td><td>Soft start failure</td><td>9</td><td>Critical</td></tr><tr><td>Not defined</td><td>Not defined</td><td>Not<br/>defined</td><td></td></tr></table>

# **Appendix 4 ESS alarm code**
<table><tr><th>Alarm Code</th><th>Alarm Description</th><th>Bit</th><th>Severity<br/><strong>Level</strong></th></tr><tr><td>2001</td><td>Software version mismatch</td><td>0</td><td>Critical</td></tr><tr><td>2002</td><td>The energy storage module has low<br/>insulation resistance to ground</td><td>1</td><td>General</td></tr><tr><td>2003</td><td>The temperature is too high</td><td>2</td><td>Critical</td></tr><tr><td>2004</td><td>Equipment fault</td><td>3</td><td>Critical</td></tr><tr><td>2005</td><td>Under-temperature</td><td>4</td><td>Critical</td></tr><tr><td>2008</td><td>Internal protection</td><td>5</td><td>Critical</td></tr><tr><td>2009</td><td>Thermal runaway</td><td>6</td><td>Critical</td></tr><tr><td>Not defined</td><td>Not defined</td><td>Not<br/>defined</td><td></td></tr></table>

<page_footer><page_number>34</page_number> / 39</page_footer>

---

<!-- Page 41 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

# **Appendix 5 Gateway alarm code**
<table><tr><th>Alarm Code</th><th>Alarm Description</th><th>Bit</th><th>Severity<br/><br/>Level</th></tr><tr><td>3001</td><td>Software version mismatch</td><td>0</td><td>Critical</td></tr><tr><td>3002</td><td>The temperature is too high</td><td>1</td><td>Critical</td></tr><tr><td>3003</td><td>Equipment fault</td><td>2</td><td>Critical</td></tr><tr><td>3004</td><td>Excessive leakage current in<br/><br/>off-grid output</td><td>3</td><td>Critical</td></tr><tr><td>3005</td><td>N line grounding fault</td><td>4</td><td>Critical</td></tr><tr><td>3006</td><td>Abnormal phase sequence of grid<br/><br/>wiring</td><td>5</td><td>Critical</td></tr><tr><td>3007</td><td>Abnormal phase sequence of<br/><br/>inverter wiring</td><td>6</td><td>Critical</td></tr><tr><td>3008</td><td>Grid phase loss</td><td>7</td><td>Critical</td></tr><tr><td>Not defined</td><td>Not defined</td><td>Not<br/><br/>defined</td><td></td></tr></table>

# **Appendix 6 Remote EMS control mode**
<table><tr><th>Remote EMS control mode</th><th>Value</th></tr><tr><td>PCS remote control</td><td>0x00</td></tr></table>

<page_footer><page_number>35</page_number> / 39</page_footer>

---

<!-- Page 42 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>Standby</td><td>0x01</td></tr><tr><td>Maximum self-consumption</td><td>0x02</td></tr><tr><td>Command charging<br/><br/>(consume grid power first)</td><td>0x03</td></tr><tr><td>Command charging<br/><br/>(consume PV power first)</td><td>0x04</td></tr><tr><td>Command discharging<br/><br/>(output from PV first)</td><td>0x05</td></tr><tr><td>Command discharging<br/><br/>(output from ESS first)</td><td>0x06</td></tr></table>

# **Appendix 7 AC-Charger system state**
<table><tr><th>System State</th><th>Value</th></tr><tr><td>System innit</td><td>0x00</td></tr><tr><td>A1/A2</td><td>0x01</td></tr><tr><td>B1</td><td>0x02</td></tr><tr><td>B2</td><td>0x03</td></tr><tr><td>C1</td><td>0x04</td></tr><tr><td>C2</td><td>0x05</td></tr><tr><td>F</td><td>0x06</td></tr><tr><td>E</td><td>0x07</td></tr></table>

<page_footer><page_number>36</page_number> / 39</page_footer>

---

<!-- Page 43 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

# **Appendix 8 AC-Charger alarm code -- 1**
<table><tr><th>Alarm Code</th><th>Alarm Description</th><th>Bit</th><th>Severity<br/><br/>Level</th></tr><tr><td>5001_1</td><td>Grid overvoltage</td><td>0</td><td>Critical</td></tr><tr><td>5001_2</td><td>Grid undervoltage</td><td>1</td><td>Critical</td></tr><tr><td>5001_3</td><td>Overload</td><td>2</td><td>Critical</td></tr><tr><td>5001_4</td><td>Short circuit</td><td>3</td><td>Critical</td></tr><tr><td>5001_5</td><td>Charging output overcurrent</td><td>4</td><td>Critical</td></tr><tr><td>5001_6</td><td>Leak current out of limit</td><td>5</td><td>Critical</td></tr><tr><td>5001_7</td><td>Grounding fault</td><td>6</td><td>Critical</td></tr><tr><td>5001_8</td><td>Abnormal phase sequence of grid<br/><br/>wiring</td><td>7</td><td>Critical</td></tr><tr><td>5001_9</td><td>PEN Fault</td><td>8</td><td>Critical</td></tr><tr><td>Not defined</td><td>Not defined</td><td>Not<br/><br/>defined</td><td></td></tr></table>

# **Appendix 9 AC-Charger alarm code -- 2**
<table><tr><th>Alarm Code</th><th>Alarm Description</th><th>Bit</th><th>Severity<br/><br/>Level</th></tr><tr><td>5002_1</td><td>Leak current detection circuit fault</td><td>0</td><td>Critical</td></tr><tr><td>5002_2</td><td>Relay stuck</td><td>1</td><td>Critical</td></tr></table>

<page_footer><page_number>37</page_number> / 39</page_footer>

---

<!-- Page 44 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>5002_3</td><td>Pilot circuit fault</td><td>2</td><td>Critical</td></tr><tr><td>5002_4</td><td>Auxiliary power supply module<br/><br/>fault</td><td>3</td><td>Critical</td></tr><tr><td>5002_5</td><td>Electric lock fault</td><td>4</td><td>Critical</td></tr><tr><td>5002_6</td><td>Lamp panel communication fault</td><td>5</td><td>General</td></tr><tr><td>Not defined</td><td>Not defined</td><td>Not<br/><br/>defined</td><td></td></tr></table>

## **Appendix 10 AC-Charger alarm code -- 3**
<table><tr><th>Alarm Code</th><th>Alarm Description</th><th>Bit</th><th>Severity<br/><br/>Level</th></tr><tr><td>5003</td><td>Too high internal temperature</td><td>0</td><td>Critical</td></tr><tr><td>5004</td><td>Charging cable fault</td><td>1</td><td>Critical</td></tr><tr><td>5005</td><td>Meter communication fault</td><td>2</td><td>General</td></tr><tr><td>Not defined</td><td>Not defined</td><td>Not<br/><br/>defined</td><td></td></tr></table>

## **Appendix 11 DC-Charger alarm code**
<table><tr><th>Alarm Code</th><th>Alarm Description</th><th>Bit</th><th>Severity<br/><br/>Level</th></tr><tr><td>5101</td><td>Software version mismatch</td><td>0</td><td>Critical</td></tr></table>

<page_footer><page_number>38</page_number> / 39</page_footer>

---

<!-- Page 45 -->

<page_header>![logo: SIGENERGY] | Modbus Protocol</page_header>

<table><tr><td>5102</td><td>Low insulation resistance to ground</td><td>1</td><td>Critical</td></tr><tr><td>5103</td><td>Over-temperature</td><td>2</td><td>Critical</td></tr><tr><td>5104</td><td>Equipment fault</td><td>3</td><td>Critical</td></tr><tr><td>5105</td><td>Charging fault</td><td>4</td><td>Critical</td></tr><tr><td>5106</td><td>Equipment protection</td><td>5</td><td>Critical</td></tr><tr><td>Not defined</td><td>Not defined</td><td>Not defined</td><td></td></tr></table>

<page_footer><page_number>39</page_number> / 39</page_footer>
