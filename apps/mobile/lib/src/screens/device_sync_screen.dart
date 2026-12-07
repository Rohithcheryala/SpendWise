import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:mobile/src/screens/qr_scanner_screen.dart';
import 'package:mobile/src/rust/api.dart';

class DeviceSyncScreen extends StatefulWidget {
  const DeviceSyncScreen({super.key});

  @override
  State<DeviceSyncScreen> createState() => _DeviceSyncScreenState();
}

class _DeviceSyncScreenState extends State<DeviceSyncScreen> {
  int? _connId;
  bool _isConnected = false;
  bool _isConnecting = false;
  String _status = 'Disconnected';
  String _address = '';
  final TextEditingController _addressController = TextEditingController();
  final TextEditingController _requestController = TextEditingController(
    text: '{"get_categories": {"parent_id": null}}',
  );
  final List<String> _logs = [];
  final List<String> _receivedRequests = [];
  final List<String> _responsesSent = [];

  void _log(String message) {
    setState(() {
      _logs.add('${DateTime.now().toString().substring(11, 19)}: $message');
    });
  }

  Future<void> _connect() async {
    final addr = _addressController.text.trim();
    if (addr.isEmpty) {
      _log('Error: Please enter an address (e.g. 192.168.1.42:7878)');
      return;
    }

    setState(() {
      _isConnecting = true;
      _status = 'Connecting...';
    });

    try {
      final id = await connectToDevice(address: addr);
      setState(() {
        _connId = id;
        _isConnected = true;
        _isConnecting = false;
        _status = 'Connected';
        _address = addr;
        _log('Connected to $addr (connId=$id)');
      });
    } catch (e) {
      setState(() {
        _isConnecting = false;
        _status = 'Connection failed';
      });
      _log('Error: $e');
    }
  }

  Future<void> _disconnect() async {
    if (_connId == null) return;
    try {
      await closeConnection(connId: _connId!);
    } catch (e) {
      _log('Error closing: $e');
    }
    setState(() {
      _connId = null;
      _isConnected = false;
      _status = 'Disconnected';
      _log('Disconnected');
    });
  }

  Future<void> _scanQr() async {
    final scanned = await Navigator.of(context).push<String>(
      MaterialPageRoute(builder: (_) => const QrScannerScreen()),
    );
    if (scanned == null || scanned.isEmpty || !mounted) return;

    // The QR code contains a JSON payload like:
    // {"device_name":"Desktop","ip":"192.168.1.x","port":7878,"protocol":"ws"}
    // Parse it and construct a WebSocket URI.
    String address;
    try {
      final payload = jsonDecode(scanned) as Map<String, dynamic>;
      final ip = payload['ip'] as String?;
      final port = payload['port'] as int?;
      final protocol = payload['protocol'] as String? ?? 'ws';
      if (ip == null || port == null) {
        throw FormatException('QR payload missing ip or port');
      }
      address = '$protocol://$ip:$port';
    } catch (_) {
      // Not a QR payload — treat as a raw address. Ensure it has a scheme.
      address = scanned.trim();
      if (!address.startsWith('ws://') && !address.startsWith('wss://')) {
        address = 'ws://$address';
      }
    }

    setState(() {
      _addressController.text = address;
      _address = address;
    });
    _log('Scanned QR → $address');
  }

  Future<void> _sendRequest() async {
    if (_connId == null) {
      _log('Error: Not connected');
      return;
    }
    final json = _requestController.text.trim();
    if (json.isEmpty) {
      _log('Error: Enter a JSON request');
      return;
    }

    try {
      final response = await sendRequest(
        connId: _connId!,
        requestJson: json,
      );
      setState(() {
        _log('Sent: $json');
        _log('Response: $response');
        _requestController.clear();
      });
    } catch (e) {
      _log('Error sending: $e');
    }
  }

  Future<void> _pollNextRequest() async {
    if (_connId == null) return;
    try {
      final req = await nextRequest(connId: _connId!);
      if (req.isNotEmpty) {
        setState(() {
          _receivedRequests.add(req);
          _log('Received request: $req');
        });
      }
    } catch (e) {
      // No request available or connection closed — ignore silently
    }
  }

  Future<void> _respondToLastRequest() async {
    if (_connId == null || _receivedRequests.isEmpty) {
      _log('Error: No pending request to respond to');
      return;
    }
    final lastReq = _receivedRequests.last;
    final responseJson = '{"status":"ok","received":true}';
    try {
      await respondToRequest(
        connId: _connId!,
        requestJson: lastReq,
        responseJson: responseJson,
      );
      setState(() {
        _responsesSent.add(responseJson);
        _log('Responded: $responseJson');
      });
    } catch (e) {
      _log('Error responding: $e');
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Device Sync'),
        backgroundColor: _isConnected ? Colors.green : Colors.grey,
      ),
      body: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            _buildStatusCard(),
            const SizedBox(height: 16),
            _buildAddressInput(),
            const SizedBox(height: 16),
            if (_isConnected) ...[
              _buildSendRequestSection(),
              const SizedBox(height: 16),
              Expanded(
                child: _buildIncomingRequestsSection(),
              ),
              const SizedBox(height: 16),
            ] else ...[
              _buildNotConnectedHint(),
              const SizedBox(height: 16),
            ],
            Expanded(
              child: _buildLogSection(),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildStatusCard() {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Container(
                  width: 12,
                  height: 12,
                  decoration: BoxDecoration(
                    color: _isConnected ? Colors.green : Colors.red,
                    shape: BoxShape.circle,
                  ),
                ),
                const SizedBox(width: 8),
                Text(
                  _status,
                  style: const TextStyle(
                    fontSize: 18,
                    fontWeight: FontWeight.bold,
                  ),
                ),
                const Spacer(),
                if (_isConnected)
                  Text('connId: $_connId',
                      style: const TextStyle(fontSize: 12)),
              ],
            ),
            const SizedBox(height: 8),
            if (_address.isNotEmpty)
              Text('Address: $_address',
                  style: const TextStyle(fontSize: 14)),
          ],
        ),
      ),
    );
  }

  Widget _buildAddressInput() {
    return Row(
      children: [
        Expanded(
          child: TextField(
            controller: _addressController,
            decoration: const InputDecoration(
              labelText: 'Desktop IP:Port (e.g. 192.168.1.42:7878)',
              border: OutlineInputBorder(),
              hintText: 'Scan QR or type address',
            ),
            onSubmitted: (_) => _connect(),
          ),
        ),
        const SizedBox(width: 8),
        if (!_isConnected) ...[
          ElevatedButton.icon(
            onPressed: _isConnecting ? null : _scanQr,
            icon: const Icon(Icons.qr_code_scanner),
            label: const Text('Scan QR'),
          ),
          const SizedBox(width: 8),
          ElevatedButton.icon(
            onPressed: _isConnecting ? null : _connect,
            icon: const Icon(Icons.link),
            label: const Text('Connect'),
          ),
        ] else
          ElevatedButton.icon(
            onPressed: _disconnect,
            icon: const Icon(Icons.link_off),
            label: const Text('Disconnect'),
            style: ElevatedButton.styleFrom(
              backgroundColor: Colors.red,
              foregroundColor: Colors.white,
            ),
          ),
      ],
    );
  }

  @override
  void dispose() {
    _addressController.dispose();
    _requestController.dispose();
    super.dispose();
  }

  Widget _buildSendRequestSection() {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        const Text('Send Sync Request',
            style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold)),
        const SizedBox(height: 8),
        TextField(
          controller: _requestController,
          decoration: const InputDecoration(
            labelText: 'JSON request body',
            border: OutlineInputBorder(),
            hintText: '{"action":"get_categories"}',
          ),
          maxLines: 2,
        ),
        const SizedBox(height: 8),
        ElevatedButton.icon(
          onPressed: _sendRequest,
          icon: const Icon(Icons.send),
          label: const Text('Send Request'),
        ),
      ],
    );
  }

  Widget _buildIncomingRequestsSection() {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        const Text('Incoming Requests',
            style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold)),
        const SizedBox(height: 8),
        Row(
          children: [
            ElevatedButton.icon(
              onPressed: _pollNextRequest,
              icon: const Icon(Icons.refresh),
              label: const Text('Check for Requests'),
            ),
            const Spacer(),
            ElevatedButton.icon(
              onPressed: _receivedRequests.isEmpty ? null : _respondToLastRequest,
              icon: const Icon(Icons.reply),
              label: const Text('Respond to Last'),
            ),
          ],
        ),
        const SizedBox(height: 8),
        Expanded(
          child: _receivedRequests.isEmpty
              ? const Center(child: Text('No incoming requests yet'))
              : ListView.builder(
                  itemCount: _receivedRequests.length,
                  itemBuilder: (context, index) {
                    final req = _receivedRequests[index];
                    final responded = index < _responsesSent.length;
                    return Card(
                      child: ListTile(
                        title: const Text('Request'),
                        subtitle: Text(req),
                        trailing: responded
                            ? const Icon(Icons.check_circle,
                                color: Colors.green)
                            : const Icon(Icons.pending),
                      ),
                    );
                  },
                ),
        ),
      ],
    );
  }

  Widget _buildNotConnectedHint() {
    return const Center(
      child: Text(
        'Not connected. Scan the desktop QR code or enter the IP:Port manually.',
        textAlign: TextAlign.center,
        style: TextStyle(color: Colors.grey),
      ),
    );
  }

  Widget _buildLogSection() {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        const Text('Log',
            style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold)),
        const SizedBox(height: 8),
        Expanded(
          child: _logs.isEmpty
              ? const Center(child: Text('No logs yet'))
              : ListView.builder(
                  reverse: true,
                  itemCount: _logs.length,
                  itemBuilder: (context, index) {
                    final log = _logs[_logs.length - 1 - index];
                    return Text(
                      log,
                      style: const TextStyle(
                        fontFamily: 'monospace',
                        fontSize: 12,
                      ),
                    );
                  },
                ),
        ),
      ],
    );
  }
}