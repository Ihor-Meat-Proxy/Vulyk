
# WebhookAck


## Properties

Name | Type
------------ | -------------
`dispatch_id` | string
`received` | boolean
`status` | string

## Example

```typescript
import type { WebhookAck } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "dispatch_id": null,
  "received": null,
  "status": null,
} satisfies WebhookAck

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as WebhookAck
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


